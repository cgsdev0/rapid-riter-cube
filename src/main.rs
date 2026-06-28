// based on the video https://www.youtube.com/watch?v=qjWkNZ0SXfo
// by tsoding :D

use std::fmt::Display;
use std::ops::{Sub,Mul,Add};
fn set((x, y): (u16, u16), frame: &mut [u8]) {
    if y >= 38 { return; }
    if x >= 96 { return; }
    let byte = (y * 96 + x) / 8;
    let bit = 7 - x % 8;
    frame[byte as usize] |= 1 << bit;
}

fn draw_line_paper(p1: Point, p2: Point, ox: u16, oy: u16) {
    let (x, y) = paper(p1);
    println!("PU{},{};", x + ox, y + oy);
    let (x, y) = paper(p2);
    println!("PD{},{};", x + ox, y + oy);
}

fn draw_line(p1: Point, p2: Point, frame: &mut [u8]) {
    let (x, y) = paper(p1);
    println!("PU{},{}", x, y);
    let (x, y) = paper(p2);
    println!("PD{},{}", x, y);
}

#[derive(Copy, Clone)]
struct Point {
    x: f64,
    y: f64,
    z: f64
}

impl Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point{ x: self.x + other.x, y: self.y + other.y, z: self.z + other.z }
    }
}
impl Sub for Point {
    type Output = Point;
    fn sub(self, other: Point) -> Point {
        Point{ x: self.x - other.x, y: self.y - other.y, z: self.z - other.z }
    }
}
impl Mul<f64> for Point {
    type Output = Point;
    fn mul(self, s: f64) -> Point {
        Point{ x: self.x * s, y: self.y * s, z: self.z * s }
    }
}

fn paper(p: Point) -> (u16, u16) {
    (((p.x + 1.0) / 2.0 * 7650.0 / 4.0) as u16, ((-p.y + 1.0) / 2.0 * 7650.0 / 4.0) as u16)
}

fn screen(p: Point) -> (u16, u16) {
    (((p.x + 1.0) / 2.0 * 96.0) as u16, ((-p.y + 1.0) / 2.0 * 38.0) as u16)
}

fn project(p: Point) -> Point {
    Point { x: p.x/p.z, y: p.y / p.z, z: p.z }
}

fn translate(p: Point) -> Point {
    Point { x: p.x, y: p.y, z: p.z + 2.0 }
}

fn rotate(p: Point, angle: f64) -> Point {
    let c = angle.cos();
    let s = angle.sin();
    Point { x: p.x * c - p.z * s, z: p.x * s + p.z * c, y: p.y }
}


fn main() {
    let points = [
        Point{ x: 0.5, y: 0.5, z: 0.5 },
        Point{ x:-0.5, y: 0.5, z: 0.5 },
        Point{ x:-0.5, y:-0.5, z: 0.5 },
        Point{ x: 0.5, y:-0.5, z: 0.5 },

        Point{ x: 0.5, y: 0.5, z:-0.5 },
        Point{ x:-0.5, y: 0.5, z:-0.5 },
        Point{ x:-0.5, y:-0.5, z:-0.5 },
        Point{ x: 0.5, y:-0.5, z:-0.5 },
    ];
    let edges = [
        [0, 1, 2, 3, 0].as_slice(),
        [4, 5, 6, 7, 4].as_slice(),
        [0, 4].as_slice(),
        [1, 5].as_slice(),
        [2, 6].as_slice(),
        [3, 7].as_slice(),
    ];

    let frames = [0, 1, 2, 3, 4, 5, 6, 7];

    for frame in frames {
        let dt = 1.0 + (frame as f64) / 1.5;
        for set in edges {
            for pp in set.windows(2) {
                let [p, p2] = pp else { panic!("haha"); };
                let p = project(translate(rotate(points[*p], dt)));
                let p2 = project(translate(rotate(points[*p2], dt)));
                let ox = (7650.0 / 6.0) * (frame as f64);
                draw_line_paper(p, p2, ox as u16, 0);
            }
        }
    }
}
