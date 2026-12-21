//! Makes outlines with lines and curves from a field of distances

use crate::atlas::Field;
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

/// A point with false is the control point of a quadratic curve, like in TrueType
pub type Contour = Vec<(Point, bool)>;

impl Add for Point {
    type Output = Point;
    fn add(self, o: Point) -> Point {
        Point { x: self.x + o.x, y: self.y + o.y }
    }
}

impl Sub for Point {
    type Output = Point;
    fn sub(self, o: Point) -> Point {
        Point { x: self.x - o.x, y: self.y - o.y }
    }
}

impl Mul<f32> for Point {
    type Output = Point;
    fn mul(self, f: f32) -> Point {
        Point { x: self.x * f, y: self.y * f }
    }
}

impl Point {
    fn cross(self, o: Point) -> f32 {
        self.x * o.y - self.y * o.x
    }

    fn dot(self, o: Point) -> f32 {
        self.x * o.x + self.y * o.y
    }

    fn length(self) -> f32 {
        self.x.hypot(self.y)
    }
}

/// The distance between the points of a path, in pixels
const STEP: f32 = 0.25;
/// Points. The field is round near a corner, and correct again after this distance.
const ROUND: usize = 4;
/// Points. The edges at a corner are measured from ROUND to here.
const EDGE: usize = 10;
/// Pixels. Around a corner, the best circle is further away from the points. In the fonts of the game, curves have up to 0.06 and corners have 0.09 or more.
const CORNER: f32 = 0.08;
/// Pixels. The textures have waves of approximately 0.1 pixels, and the outlines must not follow them.
const TOLERANCE: f32 = 0.16;
const STRAIGHT: f32 = 0.15;

/// The outlines of the letter. The y axis points down, and the inside is on the right side of the direction, as TrueType needs it.
pub fn outlines(field: &Field) -> Vec<Contour> {
    trace(field).into_iter().filter(|points| area(points).abs() > 0.2).map(|points| Path::new(&points).fit()).collect()
}

fn area(points: &[Point]) -> f32 {
    let next = points.iter().cycle().skip(1);
    points.iter().zip(next).map(|(a, b)| a.cross(*b)).sum::<f32>() / 2.0
}

/// Marching squares: closed lines through all places where the distance is 0
fn trace(field: &Field) -> Vec<Vec<Point>> {
    let (w, h) = (field.width, field.height);
    let value = |x: usize, y: usize| field.values[y * w + x];
    // An edge between two pixels has a number: 2 * pixel to the right, 2 * pixel + 1 down
    let mut next = vec![usize::MAX; 2 * w * h];
    for y in 0..h - 1 {
        for x in 0..w - 1 {
            let corners = [value(x, y), value(x + 1, y), value(x + 1, y + 1), value(x, y + 1)];
            let edges = [2 * (y * w + x), 2 * (y * w + x + 1) + 1, 2 * ((y + 1) * w + x), 2 * (y * w + x) + 1];
            let inside = |i: usize| corners[i % 4] < 0.0;
            let connected = corners.iter().sum::<f32>() < 0.0;
            for i in (0..4).filter(|&i| inside(i) && !inside(i + 1)) {
                // two opposite corners can be inside: then they are connected, or each has its own line
                let step = if connected { 1 } else { 3 };
                let target = (1..4).map(|n| (i + n * step) % 4).find(|&j| !inside(j) && inside(j + 1));
                next[edges[i]] = target.map_or(usize::MAX, |j| edges[j]);
            }
        }
    }
    let point = |edge: usize| {
        let (x, y) = (edge / 2 % w, edge / 2 / w);
        let (dx, dy) = if edge.is_multiple_of(2) { (1, 0) } else { (0, 1) };
        let (a, b) = (value(x, y), value(x + dx, y + dy));
        let part = a / (a - b);
        // the middle of the first pixel is at 0.5
        Point { x: x as f32 + 0.5 + part * dx as f32, y: y as f32 + 0.5 + part * dy as f32 }
    };
    let mut lines = Vec::new();
    for start in 0..next.len() {
        let (mut edge, mut points) = (start, Vec::new());
        while next[edge] != usize::MAX {
            points.push(point(edge));
            edge = std::mem::replace(&mut next[edge], usize::MAX);
        }
        if points.len() > 2 {
            lines.push(points);
        }
    }
    lines
}

/// A closed line with a point after each STEP. Numbers after the last point start again at the first one.
struct Path(Vec<Point>);

/// A straight line
#[derive(Clone, Copy)]
struct Line {
    point: Point,
    direction: Point,
}

/// The start or the end of a curve
#[derive(Clone, Copy)]
struct Node {
    /// The number in the path
    number: usize,
    point: Point,
    /// Without a direction, it is a corner
    direction: Option<Point>,
}

impl Path {
    fn new(line: &[Point]) -> Path {
        let ends = || line.iter().zip(line.iter().cycle().skip(1));
        let length: f32 = ends().map(|(&a, &b)| (b - a).length()).sum();
        let count = ((length / STEP) as usize).max(8);
        let step = length / count as f32;
        let (mut points, mut place) = (Vec::with_capacity(count), 0.0);
        for (&a, &b) in ends() {
            let size = (b - a).length();
            while place < size && points.len() < count {
                points.push(a + (b - a) * (place / size));
                place += step;
            }
            place -= size;
        }
        Path(points)
    }

    fn at(&self, number: usize) -> Point {
        self.0[number % self.0.len()]
    }

    /// The result is never far away from the path, also if a letter is too small for good corners and curves
    fn fit(&self) -> Contour {
        for corners in [self.corners(), Vec::new()] {
            let contour = self.fit_corners(corners);
            if self.is_near(&contour) {
                return contour;
            }
        }
        self.0.iter().step_by(2).map(|&p| (p, true)).collect()
    }

    fn is_near(&self, contour: &Contour) -> bool {
        let line = flat(contour);
        let (old, new) = (area(&self.0), area(&line));
        // corners are outside of the path, thus the second limit is larger
        (old - new).abs() < 0.15 * old.abs() + 0.2 && is_near(&self.0, &line, 0.7) && is_near(&line, &self.0, 1.6)
    }

    fn fit_corners(&self, mut corners: Vec<usize>) -> Contour {
        let mut contour = Vec::new();
        loop {
            if corners.is_empty() {
                let nodes = self.extremes();
                for (start, end) in self.parts(&nodes, |n| n.number) {
                    self.curve(start, Node { number: end.0, ..end.1 }, &mut contour);
                }
                return contour;
            }
            // from each corner to the next one
            let parts: Vec<(usize, usize)> = self.parts(&corners, |&c| c).into_iter().map(|(start, end)| (start, end.0)).collect();
            let straight: Vec<Option<Line>> = parts.iter().map(|&(start, end)| {
                let round = ROUND.min((end - start) / 3);
                self.line(start + round, end - round).filter(|&(_, error)| error < STRAIGHT).map(|(line, _)| line)
            }).collect();
            let points: Vec<Option<Point>> = (0..parts.len()).map(|i| {
                let last = (i + parts.len() - 1) % parts.len();
                self.corner(parts[last], parts[i], straight[last], straight[i])
            }).collect();
            // Without a wrong corner, its neighbours can also change
            if let Some(wrong) = points.iter().position(Option::is_none) {
                corners.remove(wrong);
                continue;
            }
            let nodes: Vec<Node> = corners.iter().zip(points).filter_map(|(&number, point)| Some(Node { number, point: point?, direction: None })).collect();
            for ((start, end), straight) in self.parts(&nodes, |n| n.number).into_iter().zip(straight) {
                if straight.is_some() {
                    contour.push((start.point, true));
                } else {
                    self.curve(start, Node { number: end.0, ..end.1 }, &mut contour);
                }
            }
            return contour;
        }
    }

    /// Each node with the next one. The number of the next one is always larger.
    fn parts<T: Copy>(&self, nodes: &[T], number: impl Fn(&T) -> usize) -> Vec<(T, (usize, T))> {
        (0..nodes.len()).map(|i| match nodes.get(i + 1) {
            Some(next) => (nodes[i], (number(next), *next)),
            None => (nodes[i], (number(&nodes[0]) + self.0.len(), nodes[0])),
        }).collect()
    }

    /// The point where the edges before and after a corner meet. None if it is not a corner, but for example the round end of a line.
    fn corner(&self, before: (usize, usize), after: (usize, usize), straight_before: Option<Line>, straight_after: Option<Line>) -> Option<Point> {
        // not across the next corner
        let edge = |part: (usize, usize)| EDGE.min((part.1 - part.0).saturating_sub(ROUND)).max(ROUND + 2);
        let (number, count) = (after.0, self.0.len());
        let a = straight_before.or_else(|| self.line(number + count - edge(before), number + count - ROUND).map(|l| l.0))?;
        let b = straight_after.or_else(|| self.line(number + ROUND, number + edge(after)).map(|l| l.0))?;
        let (cross, old) = (a.direction.cross(b.direction), self.at(number));
        let point = (cross.abs() > 0.1).then(|| a.point + a.direction * ((b.point - a.point).cross(b.direction) / cross));
        let distance = point.map_or(f32::INFINITY, |p| (p - old).length());
        // a sharp tip is always far away from the line
        let is_tip = bend(a.direction, b.direction) > 2.3;
        match point {
            Some(point) if distance < if is_tip { 1.5 } else { 0.9 } => Some(point),
            _ => is_tip.then_some(old),
        }
    }

    /// The numbers of the points at corners
    fn corners(&self) -> Vec<usize> {
        let count = self.0.len();
        if count < 2 * EDGE + ROUND {
            return Vec::new();
        }
        let errors: Vec<f32> = (count..2 * count).map(|i| {
            let before = self.at(i - ROUND) - self.at(i - EDGE);
            let after = self.at(i + EDGE) - self.at(i + ROUND);
            match bend(before, after) {
                0.0..0.4 => 0.0,
                // round ends of lines have up to 0.1
                bend => self.circle(i - EDGE, i + EDGE) - if bend > 1.2 { CORNER + 0.02 } else { CORNER },
            }
        }).collect();
        // a corner is where the line is furthest away from its neighbours
        let heights: Vec<f32> = (count..2 * count).map(|i| (self.at(i) * 2.0 - self.at(i - EDGE) - self.at(i + EDGE)).length()).collect();
        let near = |i: usize, size: usize| (count + i - size..=count + i + size).map(move |j| j % count);
        (0..count).filter(|&i| {
            // if two are the same, the first one
            let highest = near(i, ROUND + 2).all(|j| heights[j] < heights[i] || (heights[j] == heights[i] && j >= i));
            highest && near(i, ROUND).any(|j| errors[j] > 0.0)
        }).collect()
    }

    /// The average distance of the points from the best circle
    fn circle(&self, from: usize, to: usize) -> f32 {
        let points = || (from..=to).map(|i| self.at(i));
        let count = (to - from + 1) as f32;
        let middle = points().fold(Point { x: 0.0, y: 0.0 }, Add::add) * (1.0 / count);
        let points = || points().map(|p| p - middle);
        let mut rows = [[0.0; 3]; 2];
        for p in points() {
            let square = p.dot(p);
            for (row, side) in rows.iter_mut().zip([p.x, p.y]) {
                *row = [row[0] + 2.0 * side * p.x, row[1] + 2.0 * side * p.y, row[2] + side * square];
            }
        }
        let Some([x, y]) = solve(rows) else { return 0.0 }; // all points are on a line
        let center = Point { x, y };
        let radius = (points().map(|p| p.dot(p)).sum::<f32>() / count + center.dot(center)).sqrt();
        (points().map(|p| ((p - center).length() - radius).powi(2)).sum::<f32>() / count).sqrt()
    }

    /// The best straight line, and the largest distance of a point from it
    fn line(&self, from: usize, to: usize) -> Option<(Line, f32)> {
        let points = || (from..=to).map(|i| self.at(i));
        let point = points().fold(Point { x: 0.0, y: 0.0 }, Add::add) * (1.0 / (to - from + 1) as f32);
        let (mut xx, mut xy, mut yy) = (0.0, 0.0, 0.0);
        for p in points().map(|p| p - point) {
            (xx, xy, yy) = (xx + p.x * p.x, xy + p.x * p.y, yy + p.y * p.y);
        }
        let angle = (2.0 * xy).atan2(xx - yy) / 2.0;
        let direction = Point { x: angle.cos(), y: angle.sin() };
        let forward = (self.at(to) - self.at(from)).dot(direction);
        let direction = direction * forward.signum();
        let error = points().map(|p| (p - point).cross(direction).abs()).fold(0.0, f32::max);
        (to > from).then_some((Line { point, direction }, error))
    }

    /// A round line without corners starts at its left, right, top and bottom end, like in fonts that a person draws
    fn extremes(&self) -> Vec<Node> {
        let count = self.0.len();
        let mut nodes: Vec<Node> = Vec::new();
        for axis in [Point { x: 1.0, y: 0.0 }, Point { x: 0.0, y: 1.0 }, Point { x: -1.0, y: 0.0 }, Point { x: 0.0, y: -1.0 }] {
            let best = (0..count).max_by(|&a, &b| self.at(a).dot(axis).total_cmp(&self.at(b).dot(axis))).unwrap_or(0);
            // the end can be flat: then its middle
            let flat = |i: &usize| self.at(*i).dot(axis) > self.at(best).dot(axis) - 0.05;
            let after = (best..best + count / 4).take_while(flat).count();
            let before = (0..count / 4).take_while(|i| flat(&(best + count - i))).count();
            let number = (best + count + after / 2 - before / 2) % count;
            let side = Point { x: -axis.y, y: axis.x };
            // a hole has the other direction
            let forward = (self.at(number + 2) - self.at(number + count - 2)).dot(side);
            let direction = side * forward.signum();
            nodes.push(Node { number, point: self.at(number), direction: Some(direction) });
        }
        nodes.sort_by_key(|n| n.number);
        nodes.dedup_by_key(|n| n.number);
        nodes
    }

    /// Adds the curves from `start` to `end`, without the last point
    fn curve(&self, start: Node, end: Node, contour: &mut Contour) {
        let count = end.number - start.number;
        let round = |node: Node| if node.direction.is_none() { ROUND.min(count / 3) } else { 0 };
        let (from, to) = (start.number + round(start), end.number - round(end));
        let samples: Vec<Point> = (from..=to).map(|i| self.at(i)).collect();
        let (curve, error, worst) = Cubic::fit(start, end, &samples);
        if error < TOLERANCE {
            curve.write(contour);
        } else if count < 2 * ROUND {
            // too short for a curve
            contour.extend([(start.point, true), (self.at(start.number + count / 2), true)]);
        } else {
            let number = (from + worst).clamp(start.number + count / 4, end.number - count / 4);
            // not across a corner
            let near = (number - from).min(to - number).clamp(1, EDGE - 2);
            let direction = self.at(number + near) - self.at(number + self.0.len() - near);
            let middle = Node { number, point: self.at(number), direction: Some(direction * (1.0 / direction.length().max(1e-6))) };
            self.curve(start, middle, contour);
            self.curve(middle, end, contour);
        }
    }
}

struct Cubic([Point; 4]);

impl Cubic {
    /// The best curve, its largest distance from a sample, and the number of this sample.
    /// The direction at a corner is free, at other nodes it is fixed.
    fn fit(start: Node, end: Node, samples: &[Point]) -> (Cubic, f32, usize) {
        let (first, last) = (start.point, end.point);
        let mut places = Vec::with_capacity(samples.len());
        let (mut length, mut old) = (0.0, first);
        for &p in samples {
            length += (p - old).length();
            places.push(length);
            old = p;
        }
        length += (last - old).length();
        places.iter_mut().for_each(|p| *p /= length.max(1e-6));

        // each unknown number moves one of the two control points in one direction
        let free = [Point { x: 1.0, y: 0.0 }, Point { x: 0.0, y: 1.0 }];
        let none = Point { x: 0.0, y: 0.0 };
        let moves = |direction: Option<Point>, sign: f32| direction.map_or(free, |d| [d * sign, none]);
        let (a, b) = (moves(start.direction, 1.0), moves(end.direction, -1.0));
        let mut best = (Cubic([first, first, last, last]), f32::INFINITY, samples.len() / 2);
        for _ in 0..6 {
            let mut rows = [[0.0; 5]; 4];
            for (&p, &t) in samples.iter().zip(&places) {
                let [w0, w1, w2, w3] = weights(t);
                let rest = p - first * (w0 + w1) - last * (w2 + w3);
                let parts = [a[0] * w1, a[1] * w1, b[0] * w2, b[1] * w2];
                for (row, part) in rows.iter_mut().zip(parts) {
                    (0..4).for_each(|i| row[i] += part.dot(parts[i]));
                    row[4] += part.dot(rest);
                }
            }
            for i in [1, 3] {
                if rows[i][i] == 0.0 {
                    rows[i][i] = 1.0; // this number does nothing
                }
            }
            let Some(x) = solve(rows) else { break };
            let (c1, c2) = (a[0] * x[0] + a[1] * x[1], b[0] * x[2] + b[1] * x[3]);
            let backward = (start.direction.is_some() && x[0] < 0.0) || (end.direction.is_some() && x[2] < 0.0);
            if backward || c1.length() > length || c2.length() > length {
                break;
            }
            let curve = Cubic([first, first + c1, last + c2, last]);
            let (error, worst) = curve.measure(samples, &mut places);
            if error < best.1 {
                best = (curve, error, worst);
            }
            // good enough, or too far away for a small change
            if error < TOLERANCE / 2.0 || error > 10.0 * TOLERANCE {
                break;
            }
        }
        best
    }

    fn at(&self, t: f32) -> Point {
        let w = weights(t);
        self.0[0] * w[0] + self.0[1] * w[1] + self.0[2] * w[2] + self.0[3] * w[3]
    }

    /// The largest distance from a sample, and its number. `places` gets the nearest place on the curve for each sample.
    fn measure(&self, samples: &[Point], places: &mut [f32]) -> (f32, usize) {
        const PARTS: usize = 16;
        let line: [Point; PARTS + 1] = std::array::from_fn(|i| self.at(i as f32 / PARTS as f32));
        let (mut largest, mut worst) = (0.0, 0);
        let mut side = 0;
        for (number, (&p, place)) in samples.iter().zip(places).enumerate() {
            // the samples are in sequence, thus the nearest side is the same or a later one
            let (mut smallest, mut part) = nearest(p, line[side], line[side + 1]);
            for next in side + 1..PARTS.min(side + 4) {
                let (distance, next_part) = nearest(p, line[next], line[next + 1]);
                if distance < smallest {
                    (side, smallest, part) = (next, distance, next_part);
                }
            }
            *place = (side as f32 + part) / PARTS as f32;
            if smallest > largest {
                (largest, worst) = (smallest, number);
            }
        }
        (largest, worst)
    }

    /// TrueType has only quadratic curves. Adds as many as necessary for a distance of 0.02 pixels, without the last point.
    fn write(&self, contour: &mut Contour) {
        let [a, b, c, d] = self.0;
        let difference = (d - c * 3.0 + b * 3.0 - a).length() * 3f32.sqrt() / 36.0;
        let count = (difference / 0.02).cbrt().ceil().max(1.0);
        let slope = |t: f32| ((b - a) * ((1.0 - t) * (1.0 - t)) + (c - b) * (2.0 * t * (1.0 - t)) + (d - c) * (t * t)) * 3.0;
        for i in 0..count as usize {
            let (t, next) = (i as f32 / count, (i + 1) as f32 / count);
            let (start, end) = (self.at(t), self.at(next));
            let control = (start + end) * 0.5 + (slope(t) - slope(next)) * ((next - t) / 4.0);
            contour.extend([(start, true), (control, false)]);
        }
    }
}

/// How much each of the four points of a cubic curve counts at `t`
fn weights(t: f32) -> [f32; 4] {
    let s = 1.0 - t;
    [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t]
}

/// Only lines: each curve gets 6
fn flat(contour: &Contour) -> Vec<Point> {
    let mut points = Vec::new();
    for (i, &(point, on)) in contour.iter().enumerate() {
        if on {
            points.push(point);
            continue;
        }
        // a control point is always between two other points
        let (start, end) = (contour[i - 1].0, contour[(i + 1) % contour.len()].0);
        points.extend((1..6).map(|n| n as f32 / 6.0).map(|t| start * ((1.0 - t) * (1.0 - t)) + point * (2.0 * t * (1.0 - t)) + end * (t * t)));
    }
    points
}

/// True if no point is further away from the closed line
fn is_near(points: &[Point], line: &[Point], limit: f32) -> bool {
    let count = line.len();
    let mut last = 0;
    points.iter().all(|&p| {
        // usually, it is the same side as for the last point, or one next to it
        let mut sides = (0..=count / 2).flat_map(|n| [last + n, last + count - n]).map(|side| side % count);
        let found = sides.find(|&side| nearest(p, line[side], line[(side + 1) % count]).0 < limit);
        last = found.unwrap_or(last);
        found.is_some()
    })
}

/// The distance of a point from a line between two points, and the nearest place from 0 to 1
fn nearest(p: Point, a: Point, b: Point) -> (f32, f32) {
    let (side, to) = (b - a, p - a);
    let part = (to.dot(side) / side.dot(side).max(1e-9)).clamp(0.0, 1.0);
    ((to - side * part).length(), part)
}

/// The angle between two directions in radians, from 0 to pi
fn bend(a: Point, b: Point) -> f32 {
    a.cross(b).atan2(a.dot(b)).abs()
}

/// Solves linear equations. The last number of each row is the right side.
fn solve<const N: usize, const M: usize>(mut rows: [[f32; M]; N]) -> Option<[f32; N]> {
    for i in 0..N {
        let best = (i..N).max_by(|&a, &b| rows[a][i].abs().total_cmp(&rows[b][i].abs()))?;
        rows.swap(i, best);
        let row = rows[i];
        if row[i].abs() < 1e-5 {
            return None;
        }
        for other in (0..N).filter(|&o| o != i) {
            let factor = rows[other][i] / row[i];
            rows[other].iter_mut().zip(row).for_each(|(value, r)| *value -= factor * r);
        }
    }
    Some(std::array::from_fn(|i| rows[i][M - 1] / rows[i][i]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `distance` is the distance from the edge in pixels, less than 0 inside. The textures have the same steps.
    fn outlines_of(distance: impl Fn(Point) -> f32) -> Vec<Contour> {
        let values = (0..40 * 40).map(|i| {
            let p = Point { x: (i % 40) as f32 + 0.5, y: (i / 40) as f32 + 0.5 };
            (distance(p) * 14.0 + 127.5).round().clamp(0.0, 255.0) - 127.5
        }).collect();
        outlines(&Field { width: 40, height: 40, values })
    }

    fn rectangle(p: Point, left: f32, top: f32, right: f32, bottom: f32) -> f32 {
        (left - p.x).max(p.x - right).max(top - p.y).max(p.y - bottom)
    }

    #[test]
    fn corners_stay_sharp() {
        let contours = outlines_of(|p| rectangle(p, 8.3, 6.0, 30.0, 25.6));
        assert_eq!(contours.len(), 1);
        let contour = &contours[0];
        assert!(contour.len() == 4 && contour.iter().all(|c| c.1), "{contour:?}");
        for (x, y) in [(8.3, 6.0), (30.0, 6.0), (30.0, 25.6), (8.3, 25.6)] {
            assert!(contour.iter().any(|(p, _)| (*p - Point { x, y }).length() < 0.1), "{x} {y} {contour:?}");
        }
    }

    #[test]
    fn circles_stay_round() {
        let center = Point { x: 20.2, y: 19.7 };
        for radius in [2.0, 3.0, 8.0, 15.0] {
            let contours = outlines_of(|p| (p - center).length() - radius);
            assert_eq!(contours.len(), 1);
            let line = flat(&contours[0]);
            assert!(line.iter().all(|&p| ((p - center).length() - radius).abs() < 0.15), "{radius} {line:?}");
            assert!(contours[0].len() < 40 && contours[0].iter().any(|c| !c.1));
        }
    }

    #[test]
    fn holes_have_the_other_direction() {
        let contours = outlines_of(|p| rectangle(p, 5.0, 5.0, 35.0, 35.0).max(-rectangle(p, 12.0, 12.0, 28.0, 28.0)));
        let mut areas: Vec<f32> = contours.iter().map(|c| area(&flat(c))).collect();
        areas.sort_by(f32::total_cmp);
        // the y axis points down: a positive area is clockwise, as TrueType needs it
        assert!(areas.len() == 2 && (areas[0] + 256.0).abs() < 3.0 && (areas[1] - 900.0).abs() < 5.0, "{areas:?}");
    }

    #[test]
    fn nothing_inside() {
        assert!(outlines_of(|_| 5.0).is_empty());
    }
}
