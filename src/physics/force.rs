use crate::physics::Vector;
use crate::physics::Point;
use std::f64::consts::{TAU,PI,FRAC_PI_2,FRAC_PI_4};
use std::cmp::Ordering;

pub fn velocity_to_distance(v: f64, t: f64) -> f64 {
  (v / 2.0) * t.powi(2)
}

pub fn distance_to_velocity(d: f64, t: f64) -> f64 {
  d / t
}

pub fn force_to_distance(f: f64, t: f64) -> f64 {
  (f / 6.0) * t.powi(3)
}

pub fn time_to_distance(v: f64, f: f64, t: f64) -> f64 {
  v * t + ((f / 2.0) * t.powf(2.0))
}

pub fn distance_to_time(f: f64, d: f64) -> f64 {
  f64::sqrt(2.0 * d / f)
}

pub fn sinimize(ideal: Vector, current: Vector, force: f64) -> Vector {
  let time = distance_to_time(force, ideal.magnitude);
  let nv = current * time + ideal * time;
  let rd = ideal.radian_delta(nv.direction);

  Vector::new(
    nv.direction - FRAC_PI_2,
    nv.magnitude * time * rd.sin()
  )
}

pub fn wobble_adjust(ideal: Vector, current: Vector, force: f64) -> Vector {
  ideal + sinimize(ideal, current, force)
}

pub fn sharp_adjust(ideal: Vector, current: Vector, force: f64) -> Vector {
  let time = distance_to_time(force, ideal.magnitude);
  let nv = current * time + ideal * time;
  let rd = ideal.radian_delta(nv.direction);

  ideal + sinimize(ideal, current, force) * 1.6
}
