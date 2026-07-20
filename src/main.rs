mod draw;
mod fill;
mod geometry;

use draw::draw_outline;
use fill::scanline_fill;
use geometry::Shape;
use image::{Rgb, RgbImage};

const WIDTH: u32 = 800;
const HEIGHT: u32 = 450;

fn main() {
    let mut img = RgbImage::from_pixel(WIDTH, HEIGHT, Rgb([255, 255, 255]));

    let poligono1: Vec<(f64, f64)> = vec![
        (165.0, 380.0),
        (185.0, 360.0),
        (180.0, 330.0),
        (207.0, 345.0),
        (233.0, 330.0),
        (230.0, 360.0),
        (250.0, 380.0),
        (220.0, 385.0),
        (205.0, 410.0),
        (193.0, 383.0),
    ];

    let poligono2: Vec<(f64, f64)> = vec![
        (321.0, 335.0),
        (288.0, 286.0),
        (339.0, 251.0),
        (374.0, 302.0),
    ];

    let poligono3: Vec<(f64, f64)> = vec![(377.0, 249.0), (411.0, 197.0), (436.0, 249.0)];

    let poligono4: Vec<(f64, f64)> = vec![
        (413.0, 177.0),
        (448.0, 159.0),
        (502.0, 88.0),
        (553.0, 53.0),
        (535.0, 36.0),
        (676.0, 37.0),
        (660.0, 52.0),
        (750.0, 145.0),
        (761.0, 179.0),
        (672.0, 192.0),
        (659.0, 214.0),
        (615.0, 214.0),
        (632.0, 230.0),
        (580.0, 230.0),
        (597.0, 215.0),
        (552.0, 214.0),
        (517.0, 144.0),
        (466.0, 180.0),
    ];

    // Agujero dentro del poligono 4: no se pinta (regla even-odd).
    let poligono5: Vec<(f64, f64)> = vec![
        (682.0, 175.0),
        (708.0, 120.0),
        (735.0, 148.0),
        (739.0, 170.0),
    ];

    let shapes = vec![
        Shape::new(vec![poligono1], [255, 99, 71], [139, 0, 0]),
        Shape::new(vec![poligono2], [65, 105, 225], [0, 0, 139]),
        Shape::new(vec![poligono3], [60, 179, 113], [0, 100, 0]),
        Shape::new(vec![poligono4, poligono5], [238, 130, 238], [148, 0, 211]),
    ];

    for shape in &shapes {
        scanline_fill(shape, &mut img);
        for contour in &shape.contours {
            draw_outline(contour, shape.stroke, &mut img);
        }
    }

    img.save("out.png").expect("no se pudo guardar out.png");
    println!("out.png generado correctamente ({WIDTH}x{HEIGHT})");
}
