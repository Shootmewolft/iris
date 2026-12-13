use iris_domain::document::Rect;
use iris_domain::ocr::{PageSize, page_fraction};

const PAGE: PageSize = PageSize {
    width_pt: 600.0,
    height_pt: 800.0,
};

#[test]
fn a_region_becomes_a_fraction_of_the_page() {
    let region = Rect {
        x: 60.0,
        y: 200.0,
        width: 300.0,
        height: 80.0,
    };
    assert_eq!(
        page_fraction(region, PAGE),
        Some(Rect {
            x: 0.1,
            y: 0.25,
            width: 0.5,
            height: 0.1,
        })
    );
}

#[test]
fn a_region_spilling_off_the_page_is_cut_at_its_edges() {
    let region = Rect {
        x: -60.0,
        y: 720.0,
        width: 300.0,
        height: 200.0,
    };
    assert_eq!(
        page_fraction(region, PAGE),
        Some(Rect {
            x: 0.0,
            y: 0.9,
            width: 0.4,
            height: 0.1,
        })
    );
}

#[test]
fn a_region_outside_the_page_has_no_fraction() {
    let region = Rect {
        x: 700.0,
        y: 10.0,
        width: 50.0,
        height: 50.0,
    };
    assert_eq!(page_fraction(region, PAGE), None);
}

#[test]
fn a_page_without_size_has_no_fractions() {
    let region = Rect {
        x: 0.0,
        y: 0.0,
        width: 10.0,
        height: 10.0,
    };
    let empty = PageSize {
        width_pt: 0.0,
        height_pt: 800.0,
    };
    assert_eq!(page_fraction(region, empty), None);
}
