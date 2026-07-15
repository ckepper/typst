use std::cell::LazyCell;

use typst_library::diag::{SourceResult, bail};
use typst_library::engine::Engine;
use typst_library::foundations::{Content, Packed, Resolve, Smart, StyleChain};
use typst_library::introspection::Locator;
use typst_library::layout::{
    Abs, Angle, Axes, FixedAlignment, Fragment, Frame, FrameItem, GroupItem, MoveElem,
    Point, Ratio, Region, Regions, Rel, RotateElem, ScaleAmount, ScaleElem, Size,
    SkewElem, Transform,
};
use typst_utils::Numeric;

/// Layout the moved content.
#[typst_macros::time(span = elem.span())]
pub fn layout_move(
    elem: &Packed<MoveElem>,
    engine: &mut Engine,
    locator: Locator,
    styles: StyleChain,
    region: Region,
) -> SourceResult<Frame> {
    let mut frame = crate::layout_frame(engine, &elem.body, locator, styles, region)?;
    let delta = Axes::new(elem.dx.resolve(styles), elem.dy.resolve(styles));
    let delta = delta.zip_map(region.size, Rel::relative_to);
    frame.translate_visual(delta.to_point());
    Ok(frame)
}

/// Layout the rotated content.
#[typst_macros::time(span = elem.span())]
pub fn layout_rotate(
    elem: &Packed<RotateElem>,
    engine: &mut Engine,
    locator: Locator,
    styles: StyleChain,
    region: Region,
) -> SourceResult<Frame> {
    let angle = elem.angle.get(styles);
    let align = elem.origin.resolve(styles);

    // Compute the new region's approximate size.
    let is_finite = region.size.is_finite();
    let size = if is_finite {
        compute_bounding_box(region.size, Transform::rotate(-angle)).1
    } else {
        Size::splat(Abs::inf())
    };

    measure_and_layout(
        engine,
        locator,
        region,
        size,
        styles,
        &elem.body,
        Transform::rotate(angle),
        align,
        elem.reflow.get(styles),
        // TODO: Calculate new baseline after rotation
        false,
    )
}

/// Whether a rotation angle is an odd multiple of 90° (i.e. 90° or 270°).
///
/// These are the only rotations that map an upright rectangle onto another, so
/// they alone can break across pages via [`layout_rotate_multi`]'s axis swap.
pub fn is_orthogonal_rotation(angle: Angle) -> bool {
    quarter_turns(angle).is_some_and(|turns| turns.rem_euclid(2) == 1)
}

/// The number of quarter turns an angle represents, if it is (very close to) a
/// whole multiple of 90°. Returns `None` for oblique angles.
fn quarter_turns(angle: Angle) -> Option<i32> {
    let quarters = angle.to_deg() / 90.0;
    let rounded = quarters.round();
    // Guard against a saturating cast: an astronomically large angle would
    // round to `i32::MAX` (odd) and be misclassified as an orthogonal rotation.
    (rounded.abs() <= i32::MAX as f64 && (quarters - rounded).abs() < 1e-6)
        .then_some(rounded as i32)
}

/// Layout a reflowing quarter-turn rotation that may break across regions.
///
/// The idea mirrors LaTeX's `lscape`: pages keep their orientation while the
/// body is laid out sideways and paginated down the page's other axis. Since a
/// 90° turn maps a rectangle onto a rectangle, we lay the body out into regions
/// with the axes swapped, let the flow break it into slices, and rigidly rotate
/// each slice into a page-oriented frame.
#[typst_macros::time(span = elem.span())]
pub fn layout_rotate_multi(
    elem: &Packed<RotateElem>,
    engine: &mut Engine,
    locator: Locator,
    styles: StyleChain,
    regions: Regions,
) -> SourceResult<Fragment> {
    let angle = elem.angle.get(styles);

    // Only paginate in an unbounded, page-like flow (a repeating final region).
    // Bounded contexts — a box, a table cell, a fixed-height container — keep
    // the rigid single-frame path: breaking a rotated label in a narrow cell is
    // never wanted, and the axis swap below assumes a page-sized break axis.
    if regions.last.is_none() {
        let region = Region::new(regions.base(), regions.expand);
        return layout_rotate(elem, engine, locator, styles, region).map(Fragment::frame);
    }

    // The axis swap below uses one uniform width (`regions.full`) for every
    // slice, so pages of differing heights can't be represented; reject that
    // rather than mislay out. (The early return guarantees `last` is `Some`.)
    // These heights already include footnote/float space, so footnotes inside
    // the rotated content — natural in a wide table — hit this too; the
    // `-footnote` test pins it. A fix would measure against the spill regions.
    if regions.backlog.iter().any(|&h| !h.approx_eq(regions.full))
        || regions.last.is_some_and(|h| !h.approx_eq(regions.full))
    {
        bail!(
            elem.span(),
            "breakable rotation requires all spanned pages to have the same height";
            hint: "footnotes or floats inside the rotated content also reserve \
                   page space and are not yet supported here"
        );
    }

    // If we start on a partially-filled region, the first slice lacks the full
    // page height. Like `lscape` starting on a fresh page, emit an empty leading
    // frame to advance; the block machinery drops a leading empty frame.
    let lead_empty =
        !regions.size.y.approx_eq(regions.full) && regions.size.y < regions.full;

    // Swap the axes: body width = page height, break-height = page width.
    // Expansion is swapped too, so nested `%`/`fr` content behaves as on a
    // flipped page rather than shrinking.
    let body_regions = Regions::repeat(
        Size::new(regions.full, regions.size.x),
        Axes::new(regions.expand.y, regions.expand.x),
    );
    let body = crate::layout_fragment(engine, &elem.body, locator, styles, body_regions)?;

    // Bake the recto orientation into each slice, rotating about the origin: the
    // bounding-box normalisation below cancels the pivot, so `origin` has no
    // effect (as in the non-breakable reflow path). Verso pages need the other
    // facing — a 180° flip about the slice centre (270° = 90° + 180°) — but the
    // physical page number is only known at finalization, so we stash that flip
    // via `mark_outward_flip` for the finalizer to apply on mirrored pages.
    let transform = Transform::rotate(angle);
    let mut frames = Vec::with_capacity(body.len() + usize::from(lead_empty));
    if lead_empty {
        frames.push(Frame::hard(Size::zero()));
    }
    for mut frame in body.into_frames() {
        let (offset, size) = compute_bounding_box(frame.size(), transform);
        frame.transform(transform);
        frame.translate_visual(offset);
        frame.set_size(size);
        // The content's orientation changed, so any baseline is meaningless.
        frame.clear_baseline();
        frames.push(mark_outward_flip(frame));
    }

    Ok(Fragment::frames(frames))
}

/// Wrap a rotated slice in a group carrying the verso flip.
///
/// The flip is a 180° turn about the slice's centre, stashed in
/// [`GroupItem::outward_flip`] for the finalizer to apply on mirrored pages.
/// The dedicated group pivots on the slice centre and leaves the inner rotation
/// untouched.
fn mark_outward_flip(slice: Frame) -> Frame {
    if slice.is_empty() {
        return slice;
    }
    let size = slice.size();
    let flip = Transform::rotate_at(Angle::deg(180.0), size.x / 2.0, size.y / 2.0);
    let mut group = GroupItem::new(slice);
    group.outward_flip = Some(flip);
    let mut wrapper = Frame::soft(size);
    wrapper.push(Point::zero(), FrameItem::Group(group));
    wrapper
}

/// Layout the scaled content.
#[typst_macros::time(span = elem.span())]
pub fn layout_scale(
    elem: &Packed<ScaleElem>,
    engine: &mut Engine,
    locator: Locator,
    styles: StyleChain,
    region: Region,
) -> SourceResult<Frame> {
    // Compute the new region's approximate size.
    let scale = resolve_scale(elem, engine, locator.relayout(), region.size, styles)?;
    let size = region
        .size
        .zip_map(scale, |r, s| if r.is_finite() { Ratio::new(1.0 / s).of(r) } else { r })
        .map(Abs::abs);

    measure_and_layout(
        engine,
        locator,
        region,
        size,
        styles,
        &elem.body,
        Transform::scale(scale.x, scale.y),
        elem.origin.resolve(styles),
        elem.reflow.get(styles),
        // TODO: Figure out where the baseline should go after a vertical flip.
        // Similar problem to >90deg rotation, as following the baseline would
        // lead text to go below the typical baseline. For now, simply do not
        // preserve the baseline if vertical scale is negative.
        scale.y.get() >= 0.0,
    )
}

/// Resolves scale parameters, preserving aspect ratio if one of the scales
/// is set to `auto`.
fn resolve_scale(
    elem: &Packed<ScaleElem>,
    engine: &mut Engine,
    locator: Locator,
    container: Size,
    styles: StyleChain,
) -> SourceResult<Axes<Ratio>> {
    fn resolve_axis(
        axis: Smart<ScaleAmount>,
        body: impl Fn() -> SourceResult<Abs>,
        styles: StyleChain,
    ) -> SourceResult<Smart<Ratio>> {
        Ok(match axis {
            Smart::Auto => Smart::Auto,
            Smart::Custom(amt) => Smart::Custom(match amt {
                ScaleAmount::Ratio(ratio) => ratio,
                ScaleAmount::Length(length) => {
                    let length = length.resolve(styles);
                    Ratio::new(length / body()?)
                }
            }),
        })
    }

    let size = LazyCell::new(|| {
        let pod = Region::new(container, Axes::splat(false));
        let frame = crate::layout_frame(engine, &elem.body, locator, styles, pod)?;
        SourceResult::Ok(frame.size())
    });

    let x = resolve_axis(
        elem.x.get(styles),
        || size.as_ref().map(|size| size.x).map_err(Clone::clone),
        styles,
    )?;

    let y = resolve_axis(
        elem.y.get(styles),
        || size.as_ref().map(|size| size.y).map_err(Clone::clone),
        styles,
    )?;

    match (x, y) {
        (Smart::Auto, Smart::Auto) => {
            bail!(elem.span(), "x and y cannot both be auto")
        }
        (Smart::Custom(x), Smart::Custom(y)) => Ok(Axes::new(x, y)),
        (Smart::Auto, Smart::Custom(v)) | (Smart::Custom(v), Smart::Auto) => {
            Ok(Axes::splat(v))
        }
    }
}

/// Layout the skewed content.
#[typst_macros::time(span = elem.span())]
pub fn layout_skew(
    elem: &Packed<SkewElem>,
    engine: &mut Engine,
    locator: Locator,
    styles: StyleChain,
    region: Region,
) -> SourceResult<Frame> {
    let ax = elem.ax.get(styles);
    let ay = elem.ay.get(styles);
    let align = elem.origin.resolve(styles);

    // Compute the new region's approximate size.
    let size = if region.size.is_finite() {
        compute_bounding_box(region.size, Transform::skew(ax, ay)).1
    } else {
        Size::splat(Abs::inf())
    };

    measure_and_layout(
        engine,
        locator,
        region,
        size,
        styles,
        &elem.body,
        Transform::skew(ax, ay),
        align,
        elem.reflow.get(styles),
        true,
    )
}

/// Applies a transformation to a frame, reflowing the layout if necessary.
#[expect(clippy::too_many_arguments)]
fn measure_and_layout(
    engine: &mut Engine,
    locator: Locator,
    region: Region,
    size: Size,
    styles: StyleChain,
    body: &Content,
    transform: Transform,
    align: Axes<FixedAlignment>,
    reflow: bool,
    keep_baseline: bool,
) -> SourceResult<Frame> {
    if reflow {
        // Measure the size of the body.
        let pod = Region::new(size, Axes::splat(false));
        let frame = crate::layout_frame(engine, body, locator.relayout(), styles, pod)?;

        // Actually perform the layout.
        let pod = Region::new(frame.size(), Axes::splat(true));
        let mut frame = crate::layout_frame(engine, body, locator, styles, pod)?;
        let Axes { x, y } = align.zip_map(frame.size(), FixedAlignment::position);

        // Compute the transform.
        let ts = Transform::translate(x, y)
            .pre_concat(transform)
            .pre_concat(Transform::translate(-x, -y));

        // Compute a new baseline that goes through the transformed baseline
        // (when seen as a hypothetical line crossing the frame at the baseline
        // height). To do this, we use the height of one point at baseline
        // height after it undergoes transformation - in this case, the middle
        // point.
        //
        // Note that, when only scaling, the chosen point doesn't matter as the
        // height of all transformed points at baseline height will be the same,
        // but, when skewing, this would ensure the new baseline will cross the
        // middle of the old baseline.
        //
        // For now, however, rotation with reflow, in particular, does not yet
        // preserve baselines as it's not yet clear that such a baseline change
        // would be an expected outcome of rotation. (For example, a 180-degree
        // rotation would cause the baseline to be above the text!)
        let new_baseline = (frame.has_baseline() && keep_baseline)
            .then(|| Point::new(frame.width() / 2.0, frame.baseline()).transform(ts).y);

        // Compute the bounding box and offset and wrap in a new frame.
        let (offset, size) = compute_bounding_box(frame.size(), ts);
        frame.transform(ts);
        frame.translate_visual(offset);
        frame.set_size(size);

        if let Some(new_baseline) = new_baseline {
            frame.set_baseline(new_baseline + offset.y);
        } else if !keep_baseline {
            // Post-transformation baseline is not clear.
            frame.clear_baseline();
        }

        Ok(frame)
    } else {
        // Layout the body.
        let mut frame = crate::layout_frame(engine, body, locator, styles, region)?;
        let Axes { x, y } = align.zip_map(frame.size(), FixedAlignment::position);

        // Compute the transform.
        let ts = Transform::translate(x, y)
            .pre_concat(transform)
            .pre_concat(Transform::translate(-x, -y));

        // Apply the transform.
        frame.transform(ts);
        Ok(frame)
    }
}

/// Computes the bounding box and offset of a transformed area.
fn compute_bounding_box(size: Size, ts: Transform) -> (Point, Size) {
    let top_left = Point::zero().transform_inf(ts);
    let top_right = Point::with_x(size.x).transform_inf(ts);
    let bottom_left = Point::with_y(size.y).transform_inf(ts);
    let bottom_right = size.to_point().transform_inf(ts);

    // We first compute the new bounding box of the rotated area.
    let min_x = top_left.x.min(top_right.x).min(bottom_left.x).min(bottom_right.x);
    let min_y = top_left.y.min(top_right.y).min(bottom_left.y).min(bottom_right.y);
    let max_x = top_left.x.max(top_right.x).max(bottom_left.x).max(bottom_right.x);
    let max_y = top_left.y.max(top_right.y).max(bottom_left.y).max(bottom_right.y);

    // Then we compute the new size of the area.
    let width = max_x - min_x;
    let height = max_y - min_y;

    (Point::new(-min_x, -min_y), Size::new(width.abs(), height.abs()))
}
