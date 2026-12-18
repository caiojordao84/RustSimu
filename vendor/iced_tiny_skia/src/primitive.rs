use crate::core::Rectangle;

#[derive(Debug, Clone, PartialEq)]
pub enum Primitive {
    /// A path filled with some paint.
    Fill {
        /// The path to fill.
        path: tiny_skia::Path,
        /// The paint to use.
        paint: tiny_skia::Paint<'static>,
        /// The fill rule to follow.
        rule: tiny_skia::FillRule,
    },
    /// A path stroked with some paint.
    Stroke {
        /// The path to stroke.
        path: tiny_skia::Path,
        /// The paint to use.
        paint: tiny_skia::Paint<'static>,
        /// The stroke settings.
        stroke: tiny_skia::Stroke,
    },
}

impl Primitive {
    /// Returns the visible bounds of the [`Primitive`].
    pub fn visible_bounds(&self) -> Rectangle {
        // RustSimu: um traço ocupa metade da espessura para cada lado; sem
        // isto, uma linha reta tinha área zero e não era redesenhada.
        let (bounds, half) = match self {
            Primitive::Fill { path, .. } => (path.bounds(), 0.0),
            Primitive::Stroke { path, stroke, .. } => {
                (path.bounds(), (stroke.width / 2.0).max(0.5))
            }
        };

        Rectangle {
            x: bounds.x() - half,
            y: bounds.y() - half,
            width: bounds.width() + 2.0 * half,
            height: bounds.height() + 2.0 * half,
        }
    }
}
