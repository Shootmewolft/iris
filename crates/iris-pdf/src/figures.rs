use crate::classify::is_caption;
use crate::layout::{Bounds, Graphic, GraphicKind, union_bounds};
use crate::lines::Line;

pub const MIN_IMAGE_SIDE: f32 = 12.0;
pub const MIN_SOLID_SIDE: f32 = 4.0;
pub const MIN_RULE_LENGTH: f32 = 20.0;
pub const CLUSTER_GAP: f32 = 12.0;
pub const MIN_SOLID_PATHS: usize = 2;
pub const MIN_VECTOR_FIGURE_SIDE: f32 = 24.0;
pub const MAX_PAGE_COVERAGE: f32 = 0.9;
pub const LABEL_MARGIN_RATIO: f32 = 1.0;
pub const MAX_LABEL_WIDTH_RATIO: f32 = 20.0;
const HALF: f32 = 0.5;

#[derive(Debug, Clone, PartialEq)]
struct Cluster {
    bounds: Bounds,
    images: usize,
    solid_paths: usize,
}

impl Cluster {
    fn of(graphic: &Graphic) -> Cluster {
        let solid = graphic.kind == GraphicKind::Path && is_solid(&graphic.bounds);
        Cluster {
            bounds: graphic.bounds,
            images: usize::from(graphic.kind == GraphicKind::Image),
            solid_paths: usize::from(solid),
        }
    }

    fn absorb(&mut self, other: &Cluster) {
        self.bounds = self.bounds.union(&other.bounds);
        self.images += other.images;
        self.solid_paths += other.solid_paths;
    }

    fn is_raster(&self) -> bool {
        self.images > 0
    }

    fn is_figure(&self) -> bool {
        self.is_raster()
            || (self.solid_paths >= MIN_SOLID_PATHS
                && self.bounds.width().min(self.bounds.height()) >= MIN_VECTOR_FIGURE_SIDE)
    }
}

fn is_solid(bounds: &Bounds) -> bool {
    bounds.width().min(bounds.height()) >= MIN_SOLID_SIDE
}

pub fn embedded_graphic_kind(images: usize, paths: usize) -> Option<GraphicKind> {
    (images > 0 || paths >= MIN_SOLID_PATHS).then_some(GraphicKind::Image)
}

pub fn horizontal_rules(graphics: &[Graphic]) -> Vec<Bounds> {
    graphics
        .iter()
        .filter(|graphic| graphic.kind == GraphicKind::Path)
        .map(|graphic| graphic.bounds)
        .filter(|bounds| bounds.height() < MIN_SOLID_SIDE && bounds.width() >= MIN_RULE_LENGTH)
        .collect()
}

fn usable(graphic: &Graphic, page_area: f32) -> bool {
    let side = graphic.bounds.width().min(graphic.bounds.height());
    let large_enough = graphic.kind == GraphicKind::Path || side >= MIN_IMAGE_SIDE;
    large_enough && graphic.bounds.area() < MAX_PAGE_COVERAGE * page_area
}

fn merge_touching(mut clusters: Vec<Cluster>, gap: f32) -> Vec<Cluster> {
    loop {
        let pair = (0..clusters.len()).find_map(|first| {
            ((first + 1)..clusters.len())
                .find(|&second| {
                    clusters[first]
                        .bounds
                        .expanded(gap)
                        .intersects(&clusters[second].bounds)
                })
                .map(|second| (first, second))
        });
        let Some((first, second)) = pair else {
            return clusters;
        };
        let moved = clusters.remove(second);
        clusters[first].absorb(&moved);
    }
}

fn is_near(region: &Bounds, line: &Line) -> bool {
    let middle = (line.bounds.x0 + line.bounds.x1) * HALF;
    let margin = LABEL_MARGIN_RATIO * line.size;
    middle >= region.x0 - margin
        && middle <= region.x1 + margin
        && line.bounds.intersects(&region.expanded(margin))
}

fn is_inside(region: &Bounds, line: &Line) -> bool {
    let middle_x = (line.bounds.x0 + line.bounds.x1) * HALF;
    let middle_y = (line.bounds.top + line.bounds.bottom) * HALF;
    middle_x >= region.x0
        && middle_x <= region.x1
        && middle_y >= region.top
        && middle_y <= region.bottom
}

fn is_label(line: &Line) -> bool {
    line.bounds.width() <= MAX_LABEL_WIDTH_RATIO * line.size
}

fn belongs_to(cluster: &Cluster, line: &Line) -> bool {
    if is_caption(&line.text()) {
        return false;
    }
    if cluster.is_raster() {
        is_inside(&cluster.bounds, line)
    } else {
        is_near(&cluster.bounds, line)
    }
}

pub fn detect_figures(
    graphics: &[Graphic],
    lines: Vec<Line>,
    page_area: f32,
) -> (Vec<Bounds>, Vec<Line>) {
    let clusters = merge_touching(
        graphics
            .iter()
            .filter(|graphic| usable(graphic, page_area))
            .map(Cluster::of)
            .collect(),
        CLUSTER_GAP,
    );
    let mut rest = lines;
    let mut regions = Vec::new();
    for cluster in clusters.into_iter().filter(Cluster::is_figure) {
        let holds_prose = !cluster.is_raster()
            && rest
                .iter()
                .any(|line| is_inside(&cluster.bounds, line) && !is_label(line));
        if holds_prose {
            continue;
        }
        let (members, others): (Vec<Line>, Vec<Line>) = rest
            .into_iter()
            .partition(|line| belongs_to(&cluster, line));
        rest = others;
        let bounds = union_bounds(members.iter().map(|line| &line.bounds))
            .map_or(cluster.bounds, |labels| labels.union(&cluster.bounds));
        regions.push(Cluster { bounds, ..cluster });
    }
    let mut figures: Vec<Bounds> = merge_touching(regions, 0.0)
        .into_iter()
        .map(|region| region.bounds)
        .collect();
    figures.sort_by(|a, b| a.top.total_cmp(&b.top).then(a.x0.total_cmp(&b.x0)));
    (figures, rest)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::layout::GraphicKind;
    use crate::lines::group_lines;
    use crate::lines::tests::{BODY, word_glyphs};

    const PAGE_AREA: f32 = 500.0 * 700.0;
    const LEFT: f32 = 60.0;

    fn bounds(x0: f32, top: f32, width: f32, height: f32) -> Bounds {
        Bounds {
            x0,
            x1: x0 + width,
            top,
            bottom: top + height,
        }
    }

    fn graphic(kind: GraphicKind, x0: f32, top: f32, width: f32, height: f32) -> Graphic {
        Graphic {
            kind,
            bounds: bounds(x0, top, width, height),
        }
    }

    fn line(text: &str, x: f32, baseline: f32) -> Line {
        group_lines(&word_glyphs(text, x, baseline, BODY))
            .pop()
            .unwrap()
    }

    fn boxes() -> Vec<Graphic> {
        vec![
            graphic(GraphicKind::Path, LEFT, 100.0, 75.0, 30.0),
            graphic(GraphicKind::Path, LEFT + 85.0, 100.0, 75.0, 30.0),
        ]
    }

    fn texts(lines: &[Line]) -> Vec<String> {
        lines.iter().map(Line::text).collect()
    }

    #[test]
    fn an_image_becomes_a_figure_region() {
        let image = graphic(GraphicKind::Image, LEFT, 100.0, 120.0, 80.0);
        let (figures, _) = detect_figures(&[image], Vec::new(), PAGE_AREA);
        assert_eq!(figures, vec![image.bounds]);
    }

    #[test]
    fn a_tiny_image_is_not_a_figure() {
        let icon = graphic(GraphicKind::Image, LEFT, 100.0, 6.0, 6.0);
        let (figures, _) = detect_figures(&[icon], Vec::new(), PAGE_AREA);
        assert!(figures.is_empty());
    }

    #[test]
    fn a_page_sized_background_is_not_a_figure() {
        let background = graphic(GraphicKind::Image, 0.0, 0.0, 500.0, 700.0);
        let (figures, _) = detect_figures(&[background], Vec::new(), PAGE_AREA);
        assert!(figures.is_empty());
    }

    #[test]
    fn text_over_an_image_belongs_to_the_figure() {
        let image = graphic(GraphicKind::Image, LEFT, 100.0, 120.0, 80.0);
        let lines = vec![
            line("inside", LEFT + 10.0, 140.0),
            line("Body text after the image.", LEFT, 200.0),
        ];
        let (figures, rest) = detect_figures(&[image], lines, PAGE_AREA);
        assert_eq!(figures, vec![image.bounds]);
        assert_eq!(texts(&rest), vec!["Body text after the image."]);
    }

    #[test]
    fn a_vector_drawing_with_its_labels_becomes_one_figure() {
        let lines = vec![
            line("segment file", LEFT, 92.0),
            line("a: 42", LEFT + 20.0, 118.0),
            line("append", LEFT + 100.0, 140.0),
        ];
        let (figures, rest) = detect_figures(&boxes(), lines, PAGE_AREA);
        assert_eq!(figures.len(), 1);
        assert!(figures[0].top < 92.0 - BODY * 0.5);
        assert!(figures[0].bottom > 140.0);
        assert!(rest.is_empty());
    }

    #[test]
    fn a_caption_next_to_a_drawing_stays_text() {
        let lines = vec![line("Figure 1. Two boxes.", LEFT, 140.0)];
        let (figures, rest) = detect_figures(&boxes(), lines, PAGE_AREA);
        assert_eq!(figures.len(), 1);
        assert!(figures[0].bottom <= 130.0);
        assert_eq!(texts(&rest), vec!["Figure 1. Two boxes."]);
    }

    #[test]
    fn thin_rules_alone_are_not_a_figure() {
        let rules = vec![
            graphic(GraphicKind::Path, LEFT, 100.0, 300.0, 0.8),
            graphic(GraphicKind::Path, LEFT, 106.0, 300.0, 0.8),
            graphic(GraphicKind::Path, LEFT, 112.0, 300.0, 0.8),
        ];
        let (figures, _) = detect_figures(&rules, Vec::new(), PAGE_AREA);
        assert!(figures.is_empty());
    }

    #[test]
    fn a_single_frame_is_not_a_figure() {
        let frame = graphic(GraphicKind::Path, LEFT, 100.0, 300.0, 60.0);
        let (figures, _) = detect_figures(&[frame], Vec::new(), PAGE_AREA);
        assert!(figures.is_empty());
    }

    #[test]
    fn drawn_shapes_around_prose_are_not_a_figure() {
        let prose = "a long line of running prose that sits inside two shaded boxes";
        let lines = vec![line(prose, LEFT + 2.0, 118.0)];
        let (figures, rest) = detect_figures(&boxes(), lines, PAGE_AREA);
        assert!(figures.is_empty());
        assert_eq!(texts(&rest), vec![prose]);
    }

    #[test]
    fn an_embedded_form_with_an_image_or_a_drawing_counts_as_a_picture() {
        assert_eq!(embedded_graphic_kind(1, 0), Some(GraphicKind::Image));
        assert_eq!(
            embedded_graphic_kind(0, MIN_SOLID_PATHS),
            Some(GraphicKind::Image)
        );
        assert_eq!(embedded_graphic_kind(0, 1), None);
    }

    #[test]
    fn horizontal_rules_are_thin_wide_paths() {
        let rule = graphic(GraphicKind::Path, LEFT, 100.0, 300.0, 0.8);
        let tick = graphic(GraphicKind::Path, LEFT, 120.0, 6.0, 0.8);
        let solid = graphic(GraphicKind::Path, LEFT, 140.0, 75.0, 30.0);
        let image = graphic(GraphicKind::Image, LEFT, 180.0, 300.0, 1.0);
        assert_eq!(
            horizontal_rules(&[rule, tick, solid, image]),
            vec![rule.bounds]
        );
    }
}
