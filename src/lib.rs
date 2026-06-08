// based on the video https://www.youtube.com/watch?v=qjWkNZ0SXfo
// by tsoding :D

use std::ops::{Sub,Mul,Add};
fn set((x, y): (u16, u16), frame: &mut [u8]) {
    if y >= 38 { return; }
    if x >= 96 { return; }
    let byte = (y * 96 + x) / 8;
    let bit = 7 - x % 8;
    frame[byte as usize] |= 1 << bit;
}

fn draw_line(p1: Point, p2: Point, frame: &mut [u8]) {
    let v = p2 - p1;
    for i in 0..100 {
        let incr = (i as f64) / 100.0;
        let point = p1 + v * incr;
        set(screen(point), frame);
    }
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

fn screen(p: Point) -> (u16, u16) {
    (((p.x + 1.0) / 2.0 * 96.0) as u16, ((-p.y + 1.0) / 2.0 * 38.0) as u16)
}

fn project(p: Point) -> Point {
    Point { x: p.x/p.z, y: p.y / p.z, z: p.z }
}

fn translate(p: Point) -> Point {
    Point { x: p.x, y: p.y * 96.0 / 38.0, z: p.z + 2.0 }
}

fn rotate(p: Point, angle: f64) -> Point {
    let c = angle.cos();
    let s = angle.sin();
    Point { x: p.x * c - p.z * s, z: p.x * s + p.z * c, y: p.y }
}


#[no_mangle]
pub extern "C" fn next_frame(frame: u16, ptr: *mut u8) -> u8 {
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

    let out = unsafe { std::slice::from_raw_parts_mut(ptr, 96 * 38 / 8) };
    if frame > 100 {
        return 1;
    }

    let dt = 1.0 + (frame as f64) / 20.0;
    // for mut p in points {
    //     set(screen(project(translate(rotate(p, dt)))), out);
    // }
    for set in edges {
        for pp in set.windows(2) {
            let [p, p2] = pp else { panic!("haha"); };
            let p = project(translate(rotate(points[*p], dt)));
            let p2 = project(translate(rotate(points[*p2], dt)));
            draw_line(p, p2, out);
        }
    }

    0
}
