#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FontTraits {
    pub monospace: bool,
    pub bold: bool,
    pub italic: bool,
    pub math: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub x0: f32,
    pub x1: f32,
    pub top: f32,
    pub bottom: f32,
}

impl Bounds {
    pub fn width(&self) -> f32 {
        self.x1 - self.x0
    }

    pub fn height(&self) -> f32 {
        self.bottom - self.top
    }

    pub fn union(&self, other: &Bounds) -> Bounds {
        Bounds {
            x0: self.x0.min(other.x0),
            x1: self.x1.max(other.x1),
            top: self.top.min(other.top),
            bottom: self.bottom.max(other.bottom),
        }
    }

    pub fn vertical_overlap(&self, other: &Bounds) -> f32 {
        (self.bottom.min(other.bottom) - self.top.max(other.top)).max(0.0)
    }

    pub fn horizontal_overlap(&self, other: &Bounds) -> f32 {
        (self.x1.min(other.x1) - self.x0.max(other.x0)).max(0.0)
    }

    pub fn expanded(&self, margin: f32) -> Bounds {
        Bounds {
            x0: self.x0 - margin,
            x1: self.x1 + margin,
            top: self.top - margin,
            bottom: self.bottom + margin,
        }
    }

    pub fn intersects(&self, other: &Bounds) -> bool {
        self.x0 <= other.x1
            && other.x0 <= self.x1
            && self.top <= other.bottom
            && other.top <= self.bottom
    }

    pub fn area(&self) -> f32 {
        self.width().max(0.0) * self.height().max(0.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glyph {
    pub ch: char,
    pub bounds: Bounds,
    pub baseline: f32,
    pub size: f32,
    pub font: FontTraits,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphicKind {
    Image,
    Path,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Graphic {
    pub kind: GraphicKind,
    pub bounds: Bounds,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PageGlyphs {
    pub width: f32,
    pub height: f32,
    pub glyphs: Vec<Glyph>,
    pub graphics: Vec<Graphic>,
}

pub fn union_bounds<'a>(mut items: impl Iterator<Item = &'a Bounds>) -> Option<Bounds> {
    let first = *items.next()?;
    Some(items.fold(first, |acc, next| acc.union(next)))
}
