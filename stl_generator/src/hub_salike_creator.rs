use common::common_for_twisty_puzzles::*;
use common::model::*;
use common::points2d;
use common::points3d::*;
use common::solid::*;
use lazy_static::*;
use num::Float;

use std::cell::RefCell;

const PI: f32 = std::f32::consts::PI;

fn sqr(x: f32) -> f32 {
  x * x
}

fn ceil01(f: f32) -> f32 {
  (f * 10.0).ceil() * 0.1
}

fn floor01(f: f32) -> f32 {
  (f * 10.0).floor() * 0.1
}

fn ceil02(f: f32) -> f32 {
  (f * 5.0).ceil() * 0.2
}

fn xy(p: Point) -> points2d::Point {
  points2d::Point { x: p.x, y: p.y }
}

const SIN0: f32 = 0.34202012;
const COS0: f32 = 0.9396926;
const TAN0: f32 = 0.36397022;
const T0: f32 = 0.01490438;

const GEAR_ERR: f32 = 0.06;
const ERR: f32 = 0.1;
//const GEAR_ERR: f32 = 0.00;
//const ERR: f32 = 0.0;
const GAP: f32 = 0.1;

const BALL: f32 = 4.76;
const OLD: f32 = 135.0;
const NUTW: f32 = 5.0;
const AXLE_R: f32 = 6.0;
const AXLE_BIG_R: f32 = 6.5;
const DISK_PLANE_TO_DROPOUT: f32 = 15.25;
const DICK_BOLT_DIST_FROM_AXLE: f32 = 22.0;
const DISC_SCREW_LEN: f32 = 10.0;
const DISC_HOLE_D: f32 = 4.6;
const AXLE_F: f32 = 5.0;

const INPUT_MOMENT: f32 = 120.0;
const CHAINLINE: f32 = 50.0;
const CHAINGEAR: f32 = 35.0;
const SPRING_W: f32 = 2.0;
const GEAR_WIDTH_FACTOR: f32 = 0.00375; // width=load*factor

#[derive(Debug)]
struct Bear {
  width: f32,
  d_in: f32,
  d_out: f32,
  max_load: f32,
}

const BLOCK1CR: f32 = 19.09062;
const SAT1: Profile = Profile { z: 17.0, x: 0.5, r_in: 7.700178, r_out: 9.8005 };
const SUN1: Profile = Profile { z: 19.0, x: 0.8, r_in: 8.9521885, r_out: 11.216579 };
const RING1: Profile = Profile { z: 53.0, x: 1.8, r_in: 26.94434, r_out: 29.174265 };

const BLOCK2CR: f32 = 19.09062;
const SAT2: Profile = Profile { z: 17.0, x: 0.5, r_in: 7.700178, r_out: 9.8005 };
const SUN2: Profile = Profile { z: 19.0, x: 0.8, r_in: 8.9521885, r_out: 11.216579 };
const RING2: Profile = Profile { z: 53.0, x: 1.8, r_in: 26.94434, r_out: 29.174265 };

const K3X5X9TN: Bear = Bear { width: 9.0, d_in: 3.0, d_out: 5.0, max_load: 1400.0 };
const K4X7X10TN: Bear = Bear { width: 10.0, d_in: 4.0, d_out: 7.0, max_load: 1920.0 };
const K5X8X10TN: Bear = Bear { width: 10.0, d_in: 5.0, d_out: 8.0, max_load: 2500.0 };
const K6X9X10TN: Bear = Bear { width: 10.0, d_in: 6.0, d_out: 9.0, max_load: 3100.0 };
const K7X10X10TN: Bear = Bear { width: 10.0, d_in: 7.0, d_out: 10.0, max_load: 3220.0 };
const K8X11X13TN: Bear = Bear { width: 13.0, d_in: 8.0, d_out: 11.0, max_load: 5000.0 };
const K9X12X13TN: Bear = Bear { width: 13.0, d_in: 9.0, d_out: 12.0, max_load: 5610.0 };

const SMALL_BEAR: Bear = Bear { width: 8.0, d_in: 10.0, d_out: 26.0, max_load: 1960.0 };
const BIG_BEAR: Bear = Bear { width: 7.0, d_in: 30.0, d_out: 42.0, max_load: 2850.0 };
const LEFT_BEAR: Bear = Bear { width: 7.0, d_in: 15.0, d_out: 28.0, max_load: 2000.0 };

const CLUTCH1_PROGRAM: [bool; 4] = [false, true, false, true];
const CLUTCH2_PROGRAM: [bool; 4] = [false, false, true, true];

#[derive(Debug)]
struct Profile {
  z: f32,
  x: f32,
  r_in: f32,
  r_out: f32,
}

impl Profile {
  fn a2t(a: f32) -> f32 {
    a.tan() - a
  }

  pub fn basic_r(&self) -> f32 {
    self.z * 0.5 * COS0
  }

  fn basic_w_angle(&self) -> f32 {
    T0 + (PI * 0.25 * COS0 + self.x * SIN0) / self.basic_r()
  }

  fn w_angle(&self, r: f32) -> f32 {
    let a = f32::min(1.0, self.basic_r() / r).acos();
    self.basic_w_angle() - Self::a2t(a)
  }

  fn inside_profile(&self, r: f32, a: f32, err: f32) -> bool {
    let t = 2.0 * PI / self.z;
    let m = self.w_angle(r);
    let m = f32::max(0.0, m - err / (self.z * 0.5 * COS0));
    let a = a.rem_euclid(t);
    let a = f32::min(a, t - a);
    a < m
  }

  fn inside_out_gear(&self, r: f32, a: f32, z: f32, w: f32) -> bool {
    if z < ERR || z > w - ERR {
      return false;
    }
    let dz = f32::max(0.0, 0.5 - (f32::min(z, w - z) - ERR));
    if r > self.r_out - GEAR_ERR - dz * 4.0 {
      return false;
    }
    if r < self.r_in - GEAR_ERR {
      return true;
    }
    self.inside_profile(r, a, GEAR_ERR)
  }

  fn inside_in_gear(&self, r: f32, a: f32, z: f32, w: f32) -> bool {
    if z < ERR || z > w - ERR {
      return false;
    }
    let dz = f32::max(0.0, 0.5 - (f32::min(z, w - z) - ERR));
    if r > self.r_out + GEAR_ERR {
      return true;
    }
    if r < self.r_in + (GEAR_ERR + dz * 4.0) {
      return false;
    }
    !self.inside_profile(r, a, -GEAR_ERR)
  }
}

mod config {
  use super::*;

  #[derive(Debug)]
  pub struct Input {
    pub part_driver: PartIndex,
    pub part_small_bear_1: PartIndex,
    pub part_small_bear_2: PartIndex,
    pub part_big_bear: PartIndex,
    pub part_cup: PartIndex,

    pub driver_z1: f32,
    pub driver_z2: f32,
    pub bbear_z1: f32,
    pub bbear_z2: f32,
    pub sbear_z1: f32,
    pub sbear_zm: f32,
    pub sbear_z2: f32,
  }

  #[derive(Debug)]
  pub struct Traction {
    pub part_bear_keeper: PartIndex,
    pub part_traction: PartIndex,
    pub part_cup: PartIndex,
    pub part_big_bear: PartIndex,

    pub traction_z1: f32,
    pub traction_z2: f32,
    pub bear_z1: f32,
    pub bear_z2: f32,
    pub cup_z1: f32,
    pub cup_z2: f32,
    pub cup_r: f32,
  }

  #[derive(Debug)]
  pub struct Stand {
    pub part_right: PartIndex,
    pub part_left: PartIndex,
    pub part_down: PartIndex,
  }

  #[derive(Debug)]
  pub struct Carrier {
    pub part_bottom: PartIndex,
    pub part_top: PartIndex,
    pub part_conn: PartIndex,
    pub part_sat_axle: PartIndex,

    pub axle_r: f32,
    pub carrier_r: f32,
    pub r_in: f32,
    pub r_out: f32,
    pub bottom_z1: f32,
    pub bottom_z2: f32,
    pub top_z1: f32,
    pub top_z2: f32,
    pub axle_loading: f32,
  }

  #[derive(Debug)]
  pub struct Sun {
    pub part: PartIndex,

    pub r_in: f32,
    pub profile: Profile,
    pub z1: f32,
    pub z2: f32,
  }

  #[derive(Debug)]
  pub struct Satellite {
    pub part: PartIndex,

    pub profile: Profile,
    pub z1: f32,
    pub z2: f32,
  }

  #[derive(Debug)]
  pub struct Ring {
    pub part: PartIndex,
    pub r_out: f32,

    pub profile: Profile,
    pub z1: f32,
    pub z2: f32,
  }

  #[derive(Debug)]
  pub struct Block {
    pub sat: Satellite,
    pub sun: Sun,
    pub ring: Ring,
    pub carrier: Carrier,
  }

  #[derive(Debug)]
  pub struct PawlSystem {
    pub part_in: PartIndex,
    pub part_pawl: PartIndex,
    pub part_out: PartIndex,

    pub contact_r: f32,
    pub z1: f32,
    pub z2: f32,
  }

  #[derive(Debug)]
  pub struct Axle {
    pub part_axle: PartIndex,
    pub part_clucth1: PartIndex,
    pub part_clucth2: PartIndex,
    pub part_control: PartIndex,
    pub part_outer_clutch_bottom_spring: PartIndex,
    pub part_outer_clutch_bottom_hard: PartIndex,
    pub part_outer_clutch_top_hard: PartIndex,
    pub part_outer_clutch_top_spring: PartIndex,
    pub control_ball_z: f32,
    pub clutch1_z: f32,
    pub clutch2_z: f32,
  }

  #[derive(Debug)]
  pub struct SimpleClutch {
    pub part_bottom_stable: PartIndex,
    pub part_bottom_shifting: PartIndex,
    pub part_top_stable: PartIndex,
    pub part_top_shifting: PartIndex,

    pub r_in_shifting: f32,
    pub r_out_shifting: f32,
    pub r_in_stable: f32,
    pub r_out_stable: f32,
    pub bottom_z1: f32,
    pub top_z1: f32,
    pub bottom_z2: f32,
    pub top_z2: f32,
  }

  #[derive(Debug)]
  pub struct Config {
    pub stand: Stand,
    pub input: Input,
    pub traction: Traction,
    pub output_ps: PawlSystem,
    pub houtput_ps: PawlSystem,
    pub inner_ps: PawlSystem,
    pub block1: Block,
    pub block2: Block,
    pub inner_clutch: SimpleClutch,
    pub part_corpus: PartIndex,
    pub axle: Axle,
  }

  fn get_width_thick(load: f32) -> (f32, f32) {
    // w*t*90 >= load
    // 8/3*w*load/pi/t**3 <= 360
    // w >= load/t/90
    //8/3*sqr(load)/t/90/pi/t**3<=360
    //8*sqr(load)<=360*3*90*pi*t**4
    //(8*sqr(load)/360/3/90/pi)**(1/4)<=t
    let mut t = ceil01((8.0 / (3.0 * 360.0 * 90.0 * PI) * sqr(load)).sqrt().sqrt());
    let mut w;
    loop {
      w = ceil02(load / t / 90.0);
      if 8.0 / 3.0 * w * load / PI / t.powi(3) <= 360.0 {
        break;
      }
      t += 0.1;
    }
    (w, t)
  }

  impl Config {
    pub fn new() -> Self {
      let part_block1 = 20000;
      let part_block2 = 30000;
      let part_input = 40000;
      let part_axle = 50000;
      let part_traction = 60000;
      let part_stand = 70000;
      let part_control = 80000;
      let part_corpus = 90000;

      let block1_ratio = 1.0 + SUN1.z / RING1.z;
      let block2_ratio = 1.0 + SUN2.z / RING2.z;
      let sat1_load = INPUT_MOMENT * block1_ratio * 1000.0 / BLOCK1CR / 4.0;
      let sat2_load = INPUT_MOMENT * block1_ratio * block2_ratio * 1000.0 / BLOCK2CR / 4.0;
      println!("loads={sat1_load},{sat2_load}");
      let (sat1_width, sat1_thick) = get_width_thick(sat1_load);
      println!("sat1 w={sat1_width}, th={sat1_thick}");
      assert!(sat1_width * sat1_thick * 90.0 > sat1_load);
      assert!(8.0 / 3.0 * sat1_width * sat1_load / PI / sat1_thick.powi(3) < 360.0);

      let (sat2_width, sat2_thick) = get_width_thick(sat2_load);
      println!("sat2 w={sat2_width}, th={sat2_thick}");
      assert!(sat2_width * sat2_thick * 90.0 > sat2_load);
      assert!(8.0 / 3.0 * sat2_width * sat2_load / PI / sat2_thick.powi(3) < 360.0);

      let sbear_z1 = -OLD * 0.5 + NUTW;
      let sbear_zm = sbear_z1 + SMALL_BEAR.width;
      let sbear_z2 = sbear_zm + SMALL_BEAR.width;
      let bbear_z1 = -CHAINLINE + 1.15 + 2.0;
      let bbear_z2 = bbear_z1 + BIG_BEAR.width;
      let driver_z1 = sbear_z1;
      let driver_z2 = bbear_z2 + 10.0;

      let input = Input {
        part_driver: part_input + 1000,
        part_small_bear_1: part_input + 100,
        part_small_bear_2: part_input + 101,
        part_big_bear: part_input + 102,
        part_cup: part_corpus,
        driver_z1,
        driver_z2,
        bbear_z1,
        bbear_z2,
        sbear_z1,
        sbear_zm,
        sbear_z2,
      };

      let output_moment = INPUT_MOMENT * block1_ratio * block2_ratio;
      let corpus_inner_r = ceil01(RING2.r_out + 2.0) + 0.5;
      let extra_gap = 1.0;

      let contact_r = DICK_BOLT_DIST_FROM_AXLE
        + DISC_HOLE_D * 0.5
        + 2.0
        + GAP
        + super::PawlSystem::in_to_contact();
      //  corpus_inner_r;

      let output_w = 8.0;
      assert!(
        contact_r * (output_w - SPRING_W * 0.5 - 2.0) * 1.5 >= output_moment,
        "Output pawl is so weak for contact r {contact_r} and moment {output_moment}!"
      );

      println!("output contact_r={contact_r}");

      let traction_z2 = OLD * 0.5 - NUTW;
      let traction_z1 = traction_z2 - 4.0;
      let bear_z2 = traction_z1 - 1.0;
      let bear_z1 = bear_z2 - BIG_BEAR.width;

      let disk_corpus_bottom = floor01(OLD * 0.5 - DISK_PLANE_TO_DROPOUT - DISC_SCREW_LEN - 1.0);

      //  let output_pawl_z2 = disk_corpus_bottom - GAP;
      //  let output_pawl_z1 = output_pawl_z2 - output_w;

      let output_pawl_z1 = disk_corpus_bottom - 2.0 - GAP - 2.0;
      let output_pawl_z2 = output_pawl_z1 + output_w;

      let cup_z1 = output_pawl_z2 - 0.5 - SPRING_W;
      let cup_z2 = cup_z1 + 6.0;

      let traction = Traction {
        part_bear_keeper: part_traction + 2,
        part_traction,
        part_cup: part_traction + 3,
        part_big_bear: part_traction + 100,

        traction_z1,
        traction_z2,
        bear_z1,
        bear_z2,
        cup_z1,
        cup_z2,
        cup_r: contact_r + 5.0,
      };

      let output_ps = PawlSystem {
        part_in: part_block2 + 4000,
        part_pawl: part_block2 + 5020,
        part_out: part_block2 + 5030,

        contact_r,
        z1: output_pawl_z1,
        z2: output_pawl_z2,
      };

      let top_z1 = output_pawl_z1;
      let top_z2 = top_z1 + 2.0;
      let bottom_z2 = top_z1 - sat2_width;
      let bottom_z1 = bottom_z2 - 2.0;

      let gear_w = ceil02(sat2_load * 0.5 * GEAR_WIDTH_FACTOR) + 1.0;
      println!("gear_w={gear_w}");

      let clutch_r_in_stable = 14.0 + GAP * 3.0;

      let sat = Satellite {
        part: part_block2 + 1000,
        profile: SAT2,
        z1: (bottom_z2 + top_z1 - gear_w) * 0.5,
        z2: (bottom_z2 + top_z1 + gear_w) * 0.5,
      };

      let sun = Sun {
        part: part_block2 + 2000,
        r_in: AXLE_BIG_R + 0.5,
        profile: SUN2,
        z1: (bottom_z2 + top_z1 - gear_w) * 0.5 - 0.5,
        z2: (bottom_z2 + top_z1 + gear_w) * 0.5 + 0.5,
      };

      let ring = Ring {
        part: part_block2 + 3000,
        r_out: ceil01(RING2.r_out) + 2.0,
        profile: RING2,
        z1: (bottom_z2 + top_z1 - gear_w) * 0.5 - 0.5,
        z2: (bottom_z2 + top_z1 + gear_w) * 0.5 + 0.5,
      };

      let carrier = Carrier {
        part_bottom: part_block2 + 4001,
        part_top: output_ps.part_in,
        part_conn: part_block2 + 4002,
        part_sat_axle: part_block2 + 4010,
        axle_r: sat2_thick * 0.5,
        carrier_r: BLOCK2CR,
        r_in: clutch_r_in_stable,
        r_out: ceil01(RING2.r_in) - 1.0,
        bottom_z1,
        bottom_z2,
        top_z1,
        top_z2,
        axle_loading: sat2_load,
      };

      assert!(carrier.r_out <= output_ps.contact_r - 5.5, "Pawls going through carrier, check!");

      let block2 = Block { sat, sun, ring, carrier };

      let top_z2 = block2.carrier.bottom_z1 - 2.0 - GAP;
      let top_z1 = top_z2 - 2.0;
      let bottom_z2 = top_z1 - sat1_width;
      let bottom_z1 = bottom_z2 - 2.0;

      let gear_w = ceil02(sat1_load * 0.5 * GEAR_WIDTH_FACTOR) + 1.0;
      println!("gear_w={gear_w}");

      let sat = Satellite {
        part: part_block1 + 1000,
        profile: SAT1,
        z1: (bottom_z2 + top_z1 - gear_w) * 0.5,
        z2: (bottom_z2 + top_z1 + gear_w) * 0.5,
      };

      let sun = Sun {
        part: part_block1 + 2000,
        r_in: AXLE_BIG_R + 0.5,
        profile: SUN1,
        z1: (bottom_z2 + top_z1 - gear_w) * 0.5 - 0.5,
        z2: (bottom_z2 + top_z1 + gear_w) * 0.5 + 0.5,
      };

      let ring = Ring {
        part: part_block1 + 3000,
        r_out: ceil01(RING1.r_out) + 2.0,
        profile: RING1,
        z1: (bottom_z1 + top_z1 - gear_w) * 0.5 - 0.5,
        z2: (bottom_z2 + top_z1 + gear_w) * 0.5 + 0.5,
      };

      let carrier = Carrier {
        part_top: part_block1 + 4000,
        part_bottom: part_block1 + 4010,
        part_conn: part_block1 + 4020,
        part_sat_axle: part_block1 + 4030,
        axle_r: sat1_thick * 0.5,
        carrier_r: BLOCK1CR,
        r_in: clutch_r_in_stable,
        r_out: ceil01(RING1.r_in) - 1.0,
        bottom_z1,
        bottom_z2,
        top_z1,
        top_z2,
        axle_loading: sat1_load,
      };

      let block1 = Block { sat, sun, ring, carrier };

      let clutch1_z = block1.sun.z1 - 1.0 - AlongClutch::center_to_border();
      let clutch2_z = clutch1_z - AlongClutch::center_to_spring_end() * 2.0 - 1.0;
      let control_ball_z = (block1.sun.z2 + block2.sun.z1) * 0.5;

      let axle = Axle {
        part_axle,
        part_clucth1: part_axle + 100,
        part_clucth2: part_axle + 200,
        part_control,
        part_outer_clutch_bottom_spring: part_axle + 21,
        part_outer_clutch_bottom_hard: part_axle + 22,
        part_outer_clutch_top_hard: part_axle + 32,
        part_outer_clutch_top_spring: part_axle + 31,
        clutch1_z,
        clutch2_z,
        control_ball_z,
      };

      let inner_clutch = SimpleClutch {
        part_bottom_stable: block1.carrier.part_bottom + 2,
        part_bottom_shifting: block1.carrier.part_bottom + 3,
        part_top_stable: block1.carrier.part_bottom,
        part_top_shifting: block1.carrier.part_bottom + 1,

        r_in_shifting: clutch_r_in_stable - 4.0 - GAP * 2.0,
        r_out_shifting: clutch_r_in_stable - 2.0 - GAP * 2.0,
        r_in_stable: clutch_r_in_stable,
        r_out_stable: clutch_r_in_stable + 2.0,
        top_z1: clutch1_z,
        top_z2: block1.carrier.bottom_z2,
        bottom_z1: clutch1_z - 7.4,
        bottom_z2: clutch1_z,
      };

      let ps_in = inner_clutch.r_out_stable + GAP;
      let contact_r = ps_in + super::PawlSystem::in_to_contact();
      let z2 = block1.carrier.bottom_z1 - GAP;
      let output_w = 7.0;
      let z1 = z2 - output_w;

      assert!(
        contact_r * (output_w - SPRING_W * 0.5 - 2.0) * 1.5 >= INPUT_MOMENT,
        "Input pawl is so weak!"
      );

      let inner_ps = PawlSystem {
        part_in: inner_clutch.part_bottom_stable,
        part_pawl: input.part_driver + 100,
        part_out: block1.ring.part,
        contact_r,
        z1,
        z2,
      };

      let z2 = axle.clutch2_z - 0.5 + GAP;
      let z1 = z2 - output_w;

      let houtput_ps = PawlSystem {
        part_in: input.part_driver + 300,
        part_pawl: input.part_driver + 400,
        part_out: input.part_driver + 500,
        contact_r,
        z1,
        z2,
      };

      let stand =
        Stand { part_right: part_stand + 1, part_left: part_stand + 2, part_down: part_stand + 3 };

      Self {
        input,
        block1,
        block2,
        traction,
        stand,
        output_ps,
        houtput_ps,
        axle,
        inner_clutch,
        inner_ps,
        part_corpus,
      }
    }
  }
}

mod clutch {
  use super::ERR;
  use super::GAP;
  use common::points2d;

  pub fn out6with(p: points2d::Point, err: f32) -> bool {
    let r = points2d::Point::from_angle(crate::PI / 12.0);
    let p = points2d::complex_mul(p, r);
    let r = points2d::Point::from_angle(crate::PI * 2.0 / 3.0);
    let p1 = points2d::complex_mul(p, r);
    let p2 = points2d::complex_mul(p1, r);
    p.y > err && p1.x > err
      || p1.y > err && p2.x > err
      || p2.y > err && p.x > err
      || p.y < -err && p1.x < -err
      || p1.y < -err && p2.x < -err
      || p2.y < -err && p.x < -err
  }

  pub fn out6(p: points2d::Point) -> bool {
    out6with(p, ERR)
  }
  pub fn out6gap(p: points2d::Point) -> bool {
    out6with(p, ERR + GAP * 0.5)
  }
  pub fn in6(p: points2d::Point) -> bool {
    out6with(p.perp(), ERR)
  }
  pub fn in6gap(p: points2d::Point) -> bool {
    out6with(p.perp(), ERR + GAP * 0.5)
  }

  pub fn in6diag(p: points2d::Point, z: f32, a: f32) -> bool {
    let r = points2d::Point::from_angle(crate::PI * 2.0 / 3.0);
    let p1 = points2d::complex_mul(p, r);
    let p2 = points2d::complex_mul(p1, r);
    let ma = crate::PI / 6.0;
    let z = 1.0 - z * 0.5;
    p.y > ERR && a > 0.0 && (a - 0.4 * ma) / ma < z
      || p1.y > ERR && a > -4.0 * ma && (a + 3.6 * ma) / ma < z
      || p2.y > ERR && a > 4.0 * ma && (a - 4.4 * ma) / ma < z
      || p.y < -ERR && a > -ma * 6.0 && (a + 5.6 * ma) / ma < z
      || p1.y < -ERR && a > 2.0 * ma && (a - 2.4 * ma) / ma < z
      || p2.y < -ERR && a > -2.0 * ma && (a + 1.6 * ma) / ma < z
  }

  pub fn in_tr(p: points2d::Point, r: f32, a: f32, or: f32) -> bool {
    let cnt = or.floor() * 5.0;
    let ca = 2.0 * crate::PI / cnt;
    let a = ((a + ca * 0.5).rem_euclid(ca) - ca * 0.5).abs();
    r < or * (1.0 - a) - ERR * 1.4
  }

  pub fn out_tr(p: points2d::Point, r: f32, a: f32, or: f32) -> bool {
    let cnt = or.floor() * 5.0;
    let ca = 2.0 * crate::PI / cnt;
    let a = ((a + ca * 0.5).rem_euclid(ca) - ca * 0.5).abs();
    r > or * (1.0 - a) + ERR * 1.4
  }

  pub fn in_long_cut(p: points2d::Point) -> bool {
    (p.x * 0.6 - p.y * 0.8).abs() < 3.0 - ERR
    // p.y > 0.0 && p.x.abs() < 3.0 - ERR
  }

  pub fn out_long_cut(p: points2d::Point) -> bool {
    (p.x * 0.6 - p.y * 0.8).abs() > 3.0 + ERR + GAP
    // p.y < 0.0 || p.x.abs() > 3.0 + ERR
  }
}

pub struct Pawl {
  start: points2d::Point,
  dir: points2d::Point,
  width: f32,
  r: f32,
  angle: f32,
  bound1: (points2d::Point, f32),
  bound2: (points2d::Point, f32),
  bound3: (points2d::Point, f32),
  spring_center: points2d::Point,
}

impl Pawl {
  fn new(contact_r: f32, l: f32) -> Self {
    use points2d::*;
    let rot_r = 2.8;
    let rot_rr = contact_r - rot_r;
    let rot_r = rot_r - GAP;
    let end_rr_lo = contact_r - GAP;
    let end_rr_hi = contact_r + 2.5;

    fn oppo_angle(a: f32, b: f32, oppo: f32) -> f32 {
      ((sqr(a) + sqr(b) - sqr(oppo)) / (2.0 * a * b)).acos()
    }

    let diag_a = (rot_r / l).asin();
    let a_lo = oppo_angle(l, rot_rr, end_rr_lo);
    let a_hi = oppo_angle(l, rot_rr, end_rr_hi);

    let start = Point { x: 0.0, y: rot_rr };
    let dir = Point::from_angle(a_lo - PI * 0.5 - diag_a);
    let dir_lo = Point::from_angle(a_lo - PI * 0.5);
    let end_lo = start + dir_lo.scale(l);
    let bound_center = start + Point { x: 0.0, y: rot_r };

    let width = 4.5 - GAP * 2.0;
    let bound1 = (bound_center, (bound_center - end_lo).len());
    let angle = a_hi - a_lo;
    let angle_v = Point::from_angle(angle);
    let bound2 = (start - complex_mul(start, angle_v.conj()), contact_r + 2.0);
    let spring_center = start - complex_mul(start, Point::from_angle(-angle - 0.5 / 3.0));
    let bound3 = (Point::ZERO, contact_r - GAP);
    Self { start, dir, width, r: rot_r, angle, bound1, bound2, bound3, spring_center }
  }

  fn inside_axle(&self, proj: points2d::Point) -> bool {
    (proj - self.start).len() < self.r - ERR
  }

  fn outside_axle(&self, proj: points2d::Point) -> bool {
    use points2d::*;
    if dot(proj - self.start, self.start) > 0.0 {
      return cross(proj, self.start).abs() > (self.r + ERR + GAP) * self.start.len();
    }
    (proj - self.start).len() > self.r + ERR + GAP || proj.len() < self.start.len() - self.r - ERR
  }

  fn inside(&self, proj: points2d::Point) -> bool {
    use points2d::*;
    if (proj - self.start).len() < self.r - ERR {
      return true;
    }
    let c = cross(self.dir, proj - self.start);
    if c > self.r - ERR || c < self.r - self.width + ERR {
      return false;
    }
    let d = dot(self.dir, proj - self.start);
    if d < 0.0 {
      return false;
    }
    if (proj - self.bound1.0).len() > self.bound1.1 - ERR {
      return false;
    }
    if (proj - self.bound2.0).len() > self.bound2.1 - ERR {
      return false;
    }
    if (proj - self.bound3.0).len() > self.bound3.1 - ERR {
      return false;
    }

    true
  }

  fn inside_no_b(&self, proj: points2d::Point) -> bool {
    use points2d::*;
    if (proj - self.start).len() < self.r - ERR {
      return true;
    }
    let c = cross(self.dir, proj - self.start);
    if c < self.r - self.width + ERR {
      return false;
    }
    let d = dot(self.dir, proj - self.start);
    if d < 0.0 {
      return false;
    }
    if (proj - self.bound1.0).len() > self.bound1.1 - ERR {
      return false;
    }
    if (proj - self.bound2.0).len() > self.bound2.1 - ERR {
      return false;
    }

    true
  }

  fn outside(&self, proj: points2d::Point) -> bool {
    use points2d::*;

    if !self.outside_axle(proj) {
      return false;
    }

    let c = cross(self.dir, proj - self.start);
    let d = dot(self.dir, proj - self.start);

    if d < 0.0 {
      if c > 0.0 && d > -self.r - ERR {
        return false;
      }
    } else {
      if c > self.r - self.width - ERR
        && (proj - self.bound1.0).len() < self.bound1.1 + ERR + GAP * 2.0
      {
        return false;
      }
    }

    if proj.x < 0.0 && proj.y > 0.0 {
      let db1 = -(d + self.r + ERR);
      let db2 = self.start.y + self.r - ERR - proj.len();
      if db1 > 0.0 && db1 * 0.3 + db2 < 0.5 {
        return false;
      }
    }

    true
  }

  fn outside_ring(&self, proj: points2d::Point) -> bool {
    use points2d::*;
    if (proj - self.bound1.0).len() > self.bound1.1 + ERR {
      return true;
    }
    if (proj - self.bound2.0).len() > self.bound2.1 + ERR {
      return true;
    }
    if (proj - self.bound3.0).len() > self.bound3.1 + ERR {
      return true;
    }
    let c = cross(self.dir, proj - self.start);
    if c > self.r + ERR {
      return true;
    }

    false
  }

  fn rotate(&self, center: points2d::Point, angle: f32) -> Self {
    use points2d::*;
    let angle_v = Point::from_angle(angle);
    Self {
      start: complex_mul(self.start - center, angle_v) + center,
      dir: complex_mul(self.dir, angle_v),
      width: self.width,
      r: self.r,
      angle: self.angle,
      bound1: (complex_mul(self.bound1.0 - center, angle_v) + center, self.bound1.1),
      bound2: (complex_mul(self.bound2.0 - center, angle_v) + center, self.bound2.1),
      bound3: (complex_mul(self.bound3.0 - center, angle_v) + center, self.bound3.1),
      spring_center: complex_mul(self.spring_center - center, angle_v) + center,
    }
  }
}

pub struct PawlSystem {
  contact_r: f32,
  r_out: f32,
  l: f32,
  z1: f32,
  z2: f32,
  iz1: f32,
  iz2: f32,
  oz1: f32,
  oz2: f32,
  cnt: usize,
  p_lo: Pawl,
  p_hi: Pawl,
  p_ulo: Pawl,
  hi_pawls_for_ring: Vec<Pawl>,
  spring_pos: i32,
  revert: bool,
  orientation: points2d::Point,
}

enum PawlSystemResult {
  None,
  In,
  Out,
  Pawl(u8),
}

impl PawlSystem {
  fn new(contact_r: f32, l: f32, z1: f32, z2: f32, cnt: usize) -> Self {
    use points2d::*;
    let mut hi_pawls_for_ring = Vec::new();

    let p_lo = Pawl::new(contact_r, l).rotate(Point::ZERO, l * 0.15 / contact_r);
    let p_hi = p_lo.rotate(p_lo.start, p_lo.angle);
    let p_ulo = p_lo.rotate(p_lo.start, -p_lo.angle * 0.1);
    let p_mid = p_lo.rotate(p_lo.start, p_lo.angle * 0.5).rotate(Point::ZERO, l / contact_r * 0.3);

    for i in 0..cnt {
      let a = i as f32 / cnt as f32 * PI;
      hi_pawls_for_ring.push(p_hi.rotate(Point::ZERO, a));
      hi_pawls_for_ring.push(p_mid.rotate(Point::ZERO, a));
    }

    let oz1 = z1;
    let oz2 = z2;
    let iz1 = z1;
    let iz2 = z2;

    let r_out = contact_r + 4.0;

    Self {
      contact_r,
      r_out,
      l,
      z1,
      z2,
      iz1,
      iz2,
      oz1,
      oz2,
      cnt,
      p_lo,
      p_hi,
      p_ulo,
      hi_pawls_for_ring,
      spring_pos: 0,
      revert: false,
      orientation: points2d::Point::X,
    }
  }

  fn iz1(mut self, iz1: f32) -> Self {
    self.iz1 = iz1;
    self
  }

  fn iz2(mut self, iz2: f32) -> Self {
    self.iz2 = iz2;
    self
  }

  fn oz1(mut self, oz1: f32) -> Self {
    self.oz1 = oz1;
    self
  }

  fn oz2(mut self, oz2: f32) -> Self {
    self.oz2 = oz2;
    self
  }

  fn spring_pos(mut self, spring_pos: i32) -> Self {
    self.spring_pos = spring_pos;
    self
  }

  fn revert(mut self) -> Self {
    self.revert = true;
    self
  }

  fn r_out(mut self, r_out: f32) -> Self {
    self.r_out = r_out;
    self
  }

  fn orientation(mut self, orientation: points2d::Point) -> Self {
    self.orientation = orientation;
    self
  }

  fn in_spring(proj: points2d::Point, r: f32, z: f32, contact_r: f32, sz: f32) -> bool {
    let zd = (z - sz).abs();
    let rd = r - (contact_r - 3.3);
    if zd < 1.0 + ERR && rd > zd - ERR {
      return true;
    }
    // if proj.y.abs() < 1.0 + ERR && rd > 0.0 || proj.y.abs() < r - (contact_r - GAP) + 1.7 {
    //   return true;
    // }
    if proj.y.abs() < 1.0 + ERR && rd > proj.y.abs() - ERR {
      return true;
    }

    false
  }

  fn in_ring(&self, proj: points2d::Point, r: f32) -> bool {
    self.p_lo.outside(proj)
      && self.p_lo.outside(-proj)
      && r < self.contact_r - 6.0 + ERR
      && proj.y.abs() < self.contact_r - 7.5 + ERR
  }

  fn in_to_contact() -> f32 {
    7.5
  }

  fn contact_to_out_default() -> f32 {
    4.0
  }

  fn get_part(&self, proj: points2d::Point, z: f32, r: f32) -> PawlSystemResult {
    if r > self.r_out - ERR {
      return PawlSystemResult::None;
    }
    let proj = if self.revert { -proj.conj() } else { proj };
    let proj = points2d::complex_mul(proj, self.orientation.conj());

    if r < self.contact_r - 7.5 + ERR {
      return PawlSystemResult::None;
    }

    if z > self.oz1 + ERR && z < self.oz2 - ERR && self.outside_clutch_impl(proj) {
      return PawlSystemResult::Out;
    }

    if z < self.iz1 + ERR || z > self.iz2 - ERR {
      return PawlSystemResult::None;
    }

    let spring_z = match self.spring_pos {
      0 => (self.z1 + self.z2) * 0.5,
      -1 => self.z1 + 2.0,
      1 => self.z2 - 2.0,
      _ => panic!("Spring_pos should me -1, 0, 1!"),
    };

    if Self::in_spring(proj, r, z, self.contact_r, spring_z) {
      return PawlSystemResult::None;
    }

    if self.in_ring(proj, r) {
      return PawlSystemResult::None;
    }
    let (p_lo, p_hi) = (&self.p_lo, &self.p_hi);
    let i1 = p_hi.inside(proj);
    let i2 = p_hi.inside(-proj);
    if i1 || i2 {
      if self.spring_pos == -1 && z < spring_z || self.spring_pos == 1 && z > spring_z {
        if !p_hi.inside_axle(proj) && !p_hi.inside_axle(-proj) {
          return PawlSystemResult::None;
        }
      }

      if (z < self.z2 - ERR && z > self.z1 + ERR) {
        return PawlSystemResult::Pawl(if i1 { 0 } else { 1 });
      } else {
        return PawlSystemResult::None;
      }
    }

    if !p_lo.outside(proj) || !p_lo.outside(-proj) || !p_hi.outside(proj) || !p_hi.outside(-proj) {
      return PawlSystemResult::None;
    }
    // }
    if r < self.contact_r - 2.0 - ERR
      || r < self.contact_r - ERR - GAP && (proj.x.abs() < 12.0 || proj.y.abs() < 6.0)
    {
      /*  if self.spring_pos == -1 && z > spring_z + 2.0 || self.spring_pos == 1 && z < spring_z - 2.0 {
        if proj.x.abs() > 13.0 && proj.y.abs() > 13.0 {
          return 0;
        }
      }*/

      return PawlSystemResult::In;
    }

    return PawlSystemResult::None;
  }

  fn outside_clutch_impl(&self, proj: points2d::Point) -> bool {
    if proj.len() < self.contact_r + ERR + GAP {
      return false;
    }
    for p_hi in &self.hi_pawls_for_ring {
      if !p_hi.outside_ring(proj) || !p_hi.outside_ring(-proj) {
        return false;
      }
    }
    true
  }

  fn outside_clutch(&self, proj: points2d::Point) -> bool {
    let proj = if self.revert { -proj.conj() } else { proj };
    let proj = points2d::complex_mul(proj, self.orientation.conj());
    self.outside_clutch_impl(proj)
  }
}

struct BallHole {
  z_center: f32,
}

#[derive(PartialEq, Eq)]
enum BallHoleResult {
  None,
  Hole,
  Over(u8),
  Ball(u8),
}

impl BallHole {
  fn new(z_center: f32) -> Self {
    Self { z_center }
  }

  fn get_part(&self, proj: points2d::Point, z: f32, r: f32, a: f32, pos: Point) -> BallHoleResult {
    let z = z - self.z_center;
    let (y, b) = if pos.y > 0.0 { (pos.y, 0) } else { (-pos.y, 1) };
    let pos = Point { x: pos.x, y, z };
    let bp = Point { x: 0.0, y: 1.0 + BALL * 0.5, z: 0.0 };

    if (bp - pos).len() < BALL * 0.5 - ERR {
      return BallHoleResult::Ball(b);
    }
    if (bp - pos).len() < BALL * 0.5 + ERR {
      return BallHoleResult::Hole;
    }

    if z < 3.0 - -ERR && z > -3.0 + ERR {
      let mut bp_check = pos;
      bp_check.y = f32::min(bp_check.y, bp.y);
      if (bp - bp_check).len() < BALL * 0.5 + ERR - GAP {
        return BallHoleResult::Over(b);
      }
      if (bp - bp_check).len() < BALL * 0.5 + ERR + GAP {
        return BallHoleResult::Hole;
      }
    }

    return BallHoleResult::None;
  }
}

struct AlongClutch {
  z_center: f32,
  extra_inner_width: f32,

  ball_hole: BallHole,
}

enum AlongClutchResult {
  None,
  Hole,
  Axle,
  Control,
  Ball(u8),
  BorderBottom,
  SpringKeepBottom,
  ClutchPartBottom,
  ControlBottom,
  ControlTop,
  ClutchPartTop,
  SpringKeepTop,
  BorderTop,
}

impl AlongClutch {
  fn new(z_center: f32, extra_inner_width: f32) -> Self {
    let ball_hole = BallHole::new(z_center);
    Self { z_center, extra_inner_width, ball_hole }
  }

  fn center_to_border() -> f32 {
    8.0
  }

  fn center_to_spring_end() -> f32 {
    7.0
  }

  fn center_to_clutch_part_near() -> f32 {
    1.4
  }

  fn center_to_clutch_part_far() -> f32 {
    2.9
  }

  fn get_part(
    &self,
    proj: points2d::Point,
    z: f32,
    r: f32,
    a: f32,
    pos: Point,
  ) -> AlongClutchResult {
    if r < AXLE_BIG_R + ERR {
      match self.ball_hole.get_part(proj, z, r, a, pos) {
        BallHoleResult::None => {}
        BallHoleResult::Hole | BallHoleResult::Over(_) => {
          if r < AXLE_R + ERR && pos.y.abs() < AXLE_F + ERR {
            return AlongClutchResult::Hole;
          }
        }
        BallHoleResult::Ball(b) => return AlongClutchResult::Ball(b),
      }
    }

    let z = z - self.z_center;
    let pos = pos - Point::Z.scale(self.z_center);

    if r < 2.5 - ERR && z > -7.0 + ERR && z < 7.0 - ERR {
      return AlongClutchResult::Control;
    }

    if r < AXLE_R + ERR && pos.y.abs() < AXLE_F + ERR {
      return AlongClutchResult::None;
    }

    let zt = z - self.extra_inner_width;
    let zb = z + self.extra_inner_width;

    if zt > 6.5 + ERR && zt < 8.0 - ERR && r < 9.5 - ERR {
      if r < 8.1 + ERR && r > 7.1 - ERR && zt < 7.0 + ERR {
        return AlongClutchResult::None;
      }
      return AlongClutchResult::BorderTop;
    }

    if zb < -6.5 - ERR && zb > -8.0 + ERR && r < 9.5 - ERR {
      if r < 8.1 + ERR && r > 7.1 - ERR && zb > -7.0 - ERR {
        return AlongClutchResult::None;
      }
      return AlongClutchResult::BorderBottom;
    }

    if r < AXLE_R + ERR + GAP * 0.5 && pos.y.abs() < AXLE_F + ERR + GAP * 0.5 {
      return AlongClutchResult::None;
    }

    if z > 1.4 + ERR && zt < 2.9 - ERR && r > 9.0 + ERR && r < 12.0 + GAP - ERR {
      return AlongClutchResult::ClutchPartTop;
    }
    if zb > -2.9 + ERR && z < -1.4 - ERR && r > 9.0 + ERR && r < 12.0 + GAP - ERR {
      return AlongClutchResult::ClutchPartBottom;
    }

    if z > 0.0 + ERR && zt < 4.0 - ERR && r < 10.0 - ERR {
      if pos.x.abs() < 2.5 + ERR && (z - 0.0) + (pos.y.abs() - AXLE_F) < 1.75 + ERR * 1.4 {
        return AlongClutchResult::None;
      }
      if r < 8.1 + ERR && r > 7.1 - ERR && zt > 3.5 - ERR {
        return AlongClutchResult::None;
      }
      if r > 9.0 - GAP - ERR && z > 1.4 - GAP - ERR && zt < 2.9 + GAP + ERR {
        return AlongClutchResult::None;
      }
      if zt > 2.4 + ERR && r > 7.1 + ERR {
        return AlongClutchResult::SpringKeepTop;
      }
      if zt < 2.4 - ERR || r < 7.1 - ERR {
        return AlongClutchResult::ControlTop;
      }
    }

    if z < 0.0 - ERR && zb > -4.0 + ERR && r < 10.0 - ERR {
      if pos.x.abs() < 2.5 + ERR && (0.0 - z) + (pos.y.abs() - 5.0) < 1.75 + ERR * 1.4 {
        return AlongClutchResult::None;
      }
      if r < 8.1 + ERR && r > 7.1 - ERR && zb < -3.5 + ERR {
        return AlongClutchResult::None;
      }
      if r > 9.0 - GAP - ERR && z < -1.4 + GAP + ERR && zb > -2.9 - GAP - ERR {
        return AlongClutchResult::None;
      }
      if zb < -2.4 - ERR && r > 7.1 + ERR {
        return AlongClutchResult::SpringKeepBottom;
      }
      if zb > -2.4 + ERR || r < 7.1 - ERR {
        return AlongClutchResult::ControlBottom;
      }
    }

    AlongClutchResult::None
  }
}

enum SectionKind {
  Sweep(f32),
  X,
  Y,
  Z(f32),
}

struct Section {
  kind: SectionKind,
  name: String,
}

pub struct HubSaLikeCreator {
  sections: Vec<Section>,
  config: config::Config,
  output_ps: PawlSystem,
  houtput_ps: PawlSystem,
  inner_ps: PawlSystem,
  control_ball_hole: BallHole,
  clutch1: AlongClutch,
  clutch2: AlongClutch,
}

impl HubSaLikeCreator {
  pub fn new() -> Self {
    let config = config::Config::new();
    let sections = vec![
      Section { kind: SectionKind::X, name: "x".to_owned() },
      Section { kind: SectionKind::Y, name: "y".to_owned() },
      Section { kind: SectionKind::Sweep(13.1), name: "sweep-outer-clutch".to_owned() },
      Section { kind: SectionKind::Z(config.block2.sat.z1 + 1.0), name: "block2".to_owned() },
      Section {
        kind: SectionKind::Z(config.traction.traction_z1 + 1.0),
        name: "traction".to_owned(),
      },
      Section {
        kind: SectionKind::Z(config.input.bbear_z2 - 2.5),
        name: "right_flange".to_owned(),
      },
      Section {
        kind: SectionKind::Z(config.output_ps.z1 + 2.5),
        name: "left_flange".to_owned(),
      },
      Section { kind: SectionKind::Z(config.output_ps.z1 + 3.0), name: "output_ps".to_owned() },
      Section {
        kind: SectionKind::Z(config.inner_clutch.bottom_z1 - 2.0),
        name: "inner_clutch".to_owned(),
      },
    ];
    let output_ps = PawlSystem::new(
      config.output_ps.contact_r,
      9.0,
      config.output_ps.z1,
      config.output_ps.z2,
      10,
    )
    .revert()
    .spring_pos(1)
    .oz1(config.output_ps.z1 - 0.5)
    .oz2(config.output_ps.z2 - 0.5 - SPRING_W)
    .r_out(config.output_ps.contact_r + 5.0);
    let inner_ps =
      PawlSystem::new(config.inner_ps.contact_r, 9.0, config.inner_ps.z1, config.inner_ps.z2, 6)
        .revert()
        .spring_pos(1)
        .oz1(config.inner_clutch.bottom_z2 - 4.0 - 1.5 - GAP * 2.0)
        .oz2(config.inner_ps.z2 - 1.5 - GAP)
        .r_out(config.inner_ps.contact_r + 5.0);
    let houtput_ps = PawlSystem::new(
      config.houtput_ps.contact_r,
      9.0,
      config.houtput_ps.z1,
      config.houtput_ps.z2,
      6,
    )
    .revert()
    .spring_pos(1)
    .oz1(config.houtput_ps.z1 - 2.0)
    .oz2(config.houtput_ps.z2 + 0.5 - 1.0 - SPRING_W)
    .iz2(config.houtput_ps.z2 + 2.0)
    .r_out(config.houtput_ps.contact_r + 5.0);
    let clutch1 = AlongClutch::new(config.axle.clutch1_z, 0.0);
    let clutch2 = AlongClutch::new(config.axle.clutch2_z, 1.0);
    let control_ball_hole = BallHole::new(config.axle.control_ball_z);
    Self { sections, config, output_ps, inner_ps, houtput_ps, clutch1, clutch2, control_ball_hole }
  }

  fn match_axle(&self, proj: points2d::Point, z: f32, r: f32, a: f32, pos: Point) -> PartIndex {
    let config = &self.config;
    let axle = &config.axle;
    if z.abs() > 80.0 - ERR {
      if z > 0.0 {
        return 0;
      }
      if z > -95.0 + ERR && z < -90.5 - ERR && pos.x.abs() < 3.0 && pos.y.abs() < 10.0 {
        return axle.part_control;
      }
      if z > -95.0 + ERR && r < 2.5 - ERR {
        if (-80.0 + ERR - z).rem_euclid(7.0) < 3.5 + ERR * 2.0 && pos.y.abs() > 2.0 - ERR {
          return 0;
        }
        return axle.part_control;
      }

      return 0;
    }
    match self.clutch1.get_part(proj, z, r, a, pos) {
      AlongClutchResult::None => {}
      AlongClutchResult::Hole => return 0,
      AlongClutchResult::Axle => {}
      AlongClutchResult::Control => {}
      AlongClutchResult::Ball(i) => return return axle.part_clucth1 + 10 + i as PartIndex,
      AlongClutchResult::BorderBottom => {}
      AlongClutchResult::SpringKeepBottom => return axle.part_clucth1 + 2,
      AlongClutchResult::ClutchPartBottom => return config.inner_clutch.part_bottom_shifting,
      AlongClutchResult::ControlBottom => return axle.part_clucth1 + 4,
      AlongClutchResult::ControlTop => return axle.part_clucth1 + 5,
      AlongClutchResult::ClutchPartTop => return config.inner_clutch.part_top_shifting,
      AlongClutchResult::SpringKeepTop => return axle.part_clucth1 + 7,
      AlongClutchResult::BorderTop => return axle.part_clucth1 + 8,
    }

    let za = z - axle.clutch2_z;

    match self.clutch2.get_part(proj, z, r, a, pos) {
      AlongClutchResult::None => {}
      AlongClutchResult::Hole => return 0,
      AlongClutchResult::Axle => {}
      AlongClutchResult::Control => {}
      AlongClutchResult::Ball(i) => return return axle.part_clucth2 + 10 + i as PartIndex,
      AlongClutchResult::BorderBottom => return axle.part_clucth2 + 1,
      AlongClutchResult::SpringKeepBottom => return axle.part_clucth2 + 2,
      AlongClutchResult::ClutchPartBottom => {
        return if za < -AlongClutch::center_to_clutch_part_far() - ERR {
          axle.part_outer_clutch_bottom_spring
        } else if za > -AlongClutch::center_to_clutch_part_far() + ERR {
          axle.part_outer_clutch_bottom_hard
        } else {
          0
        };
      }
      AlongClutchResult::ControlBottom => return axle.part_clucth2 + 4,
      AlongClutchResult::ControlTop => return axle.part_clucth2 + 5,
      AlongClutchResult::ClutchPartTop => {
        return if za > AlongClutch::center_to_clutch_part_far() + ERR {
          axle.part_outer_clutch_top_spring
        } else if za < AlongClutch::center_to_clutch_part_far() - ERR {
          axle.part_outer_clutch_top_hard
        } else {
          0
        };
      }
      AlongClutchResult::SpringKeepTop => return axle.part_clucth2 + 7,
      AlongClutchResult::BorderTop => {}
    }

    if z >= config.input.sbear_z2 + 1.0 + ERR
      && za < -AlongClutch::center_to_border() - ERR
      && r > AXLE_R + ERR + GAP
      && r < AXLE_R + 1.0 - ERR + GAP
    {
      return axle.part_clucth2 + 1;
    }

    if z >= config.input.sbear_z2 + 1.0 + ERR
      && z <= config.input.sbear_z2 + 2.0 - ERR
      && (r > AXLE_R + ERR || pos.y.abs() > AXLE_F + ERR)
      && r < AXLE_R + 1.0 - ERR + GAP
    {
      return axle.part_clucth2 + 1;
    }

    if z >= config.input.sbear_z2 + ERR
      && z <= config.input.sbear_z2 + 2.0 - ERR
      && pos.y.abs() > AXLE_F + ERR
      && r < AXLE_R - ERR + GAP
    {
      return axle.part_clucth2 + 1;
    }

    if za > ERR
      && za < AlongClutch::center_to_clutch_part_far() - ERR
      && r > 10.0 + ERR + GAP
      && r < config.inner_clutch.r_in_shifting + 2.0 - ERR
    {
      return axle.part_outer_clutch_top_hard;
    }

    if za < -ERR
      && za > -AlongClutch::center_to_clutch_part_far() + ERR
      && r > 10.0 + ERR + GAP
      && r < config.inner_clutch.r_in_shifting + 2.0 - ERR
    {
      return axle.part_outer_clutch_bottom_hard;
    }

    if r < AXLE_BIG_R + 2.0 + ERR && false {
      let hr = self.control_ball_hole.get_part(proj, z, r, a, pos);
      match hr {
        BallHoleResult::None | BallHoleResult::Over(_) => {}
        BallHoleResult::Hole => {
          if r < AXLE_BIG_R + ERR {
            return 0;
          }
        }
        BallHoleResult::Ball(b) => return axle.part_clucth2 + 12 + b as PartIndex,
      }

      if z > axle.control_ball_z - 2.3 + ERR
        && z < axle.control_ball_z + 2.3 - ERR
        && r < AXLE_BIG_R + 2.0 + ERR
      {
        if pos.y > ERR && (r > AXLE_BIG_R + ERR || hr == BallHoleResult::Over(0)) {
          return axle.part_clucth2 + 14;
        } else if pos.y < ERR && r > AXLE_BIG_R + ERR && hr == BallHoleResult::None {
          return axle.part_clucth2 + 15;
        }
      }
      match hr {
        BallHoleResult::Over(_) => return 0,
        _ => {}
      }
    }

    if r < 2.5 + GAP + ERR {
      if r < 2.5 - ERR && z < axle.clutch1_z + 5.0 - ERR {
        let mut pos = pos;
        let mut z = z;
        for (c1, c2) in CLUTCH1_PROGRAM.into_iter().zip(CLUTCH2_PROGRAM).rev() {
          if c1 && self.clutch1.ball_hole.get_part(proj, z, r, a, pos) != BallHoleResult::None {
            return 0;
          }
          if c2 && self.clutch2.ball_hole.get_part(proj, z, r, a, pos) != BallHoleResult::None {
            return 0;
          }
          z += 3.5;
          pos.z = z;
        }
        return axle.part_control;
      }
      return 0;
    }

    if z.abs() > OLD * 0.5 - NUTW {
      let a = (f32::atan2(pos.y, pos.x) / (2.0 * PI)).rem_euclid(1.0);
      let az = (z / 1.5).rem_euclid(1.0);
      let da = (a - az).rem_euclid(1.0);
      let da = (da - 0.5).abs() - 0.5;
      if r > f32::max(4.2, 3.9 + 2.0 * da.abs()) - ERR {
        return 0;
      }
    }

    if r < AXLE_F - ERR {
      return axle.part_axle;
    }
    if z > self.config.input.sbear_z2 + ERR
      && z < self.config.traction.traction_z1 - ERR
      && r < AXLE_R - ERR
      && pos.y.abs() < AXLE_F - ERR
    {
      return axle.part_axle;
    }

    if z > axle.clutch1_z + 8.0 + ERR
      && z < self.config.traction.traction_z1 - ERR
      && r < AXLE_BIG_R - ERR
    {
      return axle.part_axle;
    }

    for s in [&self.config.block1.sun, &self.config.block2.sun] {
      if z > s.z1 - 0.5 + ERR
        && z < s.z2 + 0.5 - ERR
        && r < s.r_in - ERR
        && clutch::in_tr(proj, r, a, s.r_in)
      {
        return axle.part_axle;
      }
    }

    let bri = LEFT_BEAR.d_in * 0.5;

    if z > self.config.traction.bear_z1 - 2.0 + ERR
      && z < self.config.traction.bear_z1 - ERR
      && r < bri + 2.0 - ERR
    {
      return axle.part_axle;
    }

    if z > self.config.traction.bear_z1 - 2.0 + ERR
      && z < self.config.traction.bear_z2 - ERR
      && r < bri - ERR
    {
      return axle.part_axle;
    }

    if z > self.config.traction.bear_z2 - 2.0 + ERR
      && r < bri - GAP - ERR
      && (z < self.config.traction.traction_z1 - ERR
        || z < self.config.traction.traction_z2 - ERR && clutch::in_tr(proj, r, a, bri - GAP))
    {
      return axle.part_axle;
    }

    0
  }

  fn match_stand(&self, proj: points2d::Point, z: f32, r: f32, a: f32, pos: Point) -> PartIndex {
    let h = 50.0;
    let stand = &self.config.stand;
    if z.abs() > OLD * 0.5 + 2.0 + ERR && z.abs() < 75.0 - ERR {
      if proj.x.abs() < 15.0 - ERR {
        if r < 15.0 - ERR {
          if proj.x.abs() < 4.0 + ERR && (r < 5.0 + ERR || proj.y > 0.0) {
            return 0;
          }

          return stand.part_right;
        }
        if proj.y < 0.0 && proj.y > -h - 15.0 + ERR {
          return stand.part_right;
        }
      }
      if proj.x.abs() < 35.0 - ERR {
        if proj.y < -h - 10.0 - ERR && proj.y > -h - 15.0 + ERR {
          return stand.part_right;
        }
      }
    }

    if z.abs() < 80.0 - ERR
      && proj.x.abs() < 25.0 - ERR
      && proj.y < -h - 5.0 - ERR
      && proj.y > -h - 10.0 + ERR
    {
      if z.abs() > OLD * 0.5 + 2.0 - ERR && z.abs() < 75.0 + ERR && proj.x.abs() < 15.0 + ERR {
        return 0;
      }

      if proj.x.abs() > 10.0 - ERR + sqr(z / 80.0) * 15.0 {
        return 0;
      }

      return stand.part_down;
    }

    if proj.x.abs() < 3.0 - ERR
      && proj.y > -h - 10.0 + ERR
      && z.abs() < OLD * 0.5 + 2.0 - ERR
      && OLD * 0.5 + 2.0 - z.abs() < 25.0 - (proj.y + 55.0) - ERR
    {
      return stand.part_down;
    }

    if z.abs() < OLD * 0.5 - ERR
      && proj.x.abs() < 3.0 - ERR
      && proj.y < -h - ERR
      && proj.y > -h - 10.0 + ERR
    {
      return stand.part_down;
    }

    0
  }

  fn match_right_side(
    &self,
    proj: points2d::Point,
    z: f32,
    r: f32,
    a: f32,
    pos: Point,
  ) -> PartIndex {
    let config = &self.config;
    let i = &config.input;

    let bri = SMALL_BEAR.d_out * 0.5;
    if r > AXLE_F + GAP + ERR && r < bri - ERR {
      if z > i.sbear_z1 + ERR && z < i.sbear_zm - ERR {
        return i.part_small_bear_1;
      }
      if z > i.sbear_zm + ERR && z < i.sbear_z2 - ERR {
        return i.part_small_bear_2;
      }
    }
    if r > bri + ERR && r < CHAINGEAR * 0.5 - ERR && z > i.driver_z1 + ERR && z < i.bbear_z1 - ERR {
      if z < i.bbear_z1 - 2.0 + ERR {
        let shimano_keep = points2d::Point { x: 19.0, y: 0.0 }; // 17.5 - 1.5 + 3.0
        if (proj - shimano_keep).len() < 3.0 + ERR {
          return 0;
        }
        let a120 = points2d::Point::from_angle(crate::PI * 2.0 / 3.0);
        let shimano_keep = points2d::complex_mul(shimano_keep, a120);
        if (proj - shimano_keep).len() < 3.0 + ERR {
          return 0;
        }
        let shimano_keep = points2d::complex_mul(shimano_keep, a120);
        if (proj - shimano_keep).len() < 3.0 + ERR {
          return 0;
        }
        if sqr(r - 17.25) + sqr(z - (-CHAINLINE - 1.15 - 1.25)) < sqr(1.25 + ERR) {
          return 0;
        }
      }

      return i.part_driver;
    }
    if r > bri - 2.0 + ERR
      && r < bri + 2.0 - ERR
      && z > i.sbear_z2 + ERR
      && z < i.sbear_z2 + 2.0 - ERR
    {
      return i.part_driver;
    }

    let bri = BIG_BEAR.d_in * 0.5;
    let bro = BIG_BEAR.d_out * 0.5;

    if r > bri - 2.0 + ERR && r < bri - ERR && z > i.bbear_z1 - 2.0 + ERR && z < i.bbear_z2 - ERR {
      return i.part_driver;
    }

    if r > bri - 2.0 + ERR
      && r < bri + 2.0 - ERR
      && z > i.bbear_z1 - 2.0 + ERR
      && z < i.bbear_z1 - ERR
    {
      return i.part_driver;
    }

    if r > config.inner_clutch.r_in_stable - 2.0 - GAP + ERR
      && r < config.inner_clutch.r_out_stable - 2.0 - GAP - ERR
      && z > i.sbear_z2 + ERR
      && z < config.inner_clutch.bottom_z1 - GAP - ERR
      && (z < config.inner_clutch.bottom_z1 - 2.0 - GAP - ERR || clutch::in6(proj))
      && (z < config.inner_clutch.bottom_z1 - 2.0 - GAP - 11.0 - ERR || clutch::out_long_cut(proj))
    {
      return i.part_driver;
    }

    if r > bri + GAP + ERR && r < bro - ERR && z > i.bbear_z1 + ERR && z < i.bbear_z2 - ERR {
      return i.part_big_bear;
    }

    0
  }

  fn match_block1(&self, proj: points2d::Point, z: f32, r: f32, a: f32, pos: Point) -> PartIndex {
    let config = &self.config;
    let b = &config.block1;
    let mut near_axle = false;
    let index = self.match_block(proj, z, r, a, pos, &b, &mut near_axle);
    if index != 0 {
      return index;
    }
    if near_axle {
      return 0;
    }

    let c = &b.carrier;

    if r < c.r_out - ERR
      && r > c.r_out - 2.0 + ERR
      && z > c.top_z1 + ERR
      && z < config.block2.carrier.bottom_z1 - ERR - GAP
      && (z < c.top_z2 - ERR || clutch::out6(proj))
    {
      return c.part_top;
    }

    if z > c.top_z1 + ERR
      && z < c.top_z2 + 2.0 - ERR
      && r > c.carrier_r - 1.0 + ERR
      && r < c.carrier_r + 1.0 - ERR
    {
      return c.part_top;
    }

    if z > c.bottom_z1 - 2.0 + ERR
      && z < c.bottom_z2 - ERR
      && r > c.r_in + ERR
      && r < c.r_in + 2.0 - ERR
    {
      return c.part_bottom;
    }

    if r > b.ring.profile.r_in + ERR
      && r < b.ring.r_out - ERR
      && z > c.bottom_z1 - 2.5 + ERR
      && z < c.bottom_z1 - ERR
    {
      return b.ring.part;
    }

    index
  }

  fn match_block2(&self, proj: points2d::Point, z: f32, r: f32, a: f32, pos: Point) -> PartIndex {
    let config = &self.config;
    let b = &config.block2;
    let mut near_axle = false;
    let index = self.match_block(proj, z, r, a, pos, &b, &mut near_axle);
    if index != 0 {
      return index;
    }
    if near_axle {
      return 0;
    }

    let c = &config.block2.carrier;
    let cops = &config.output_ps;

    if pos.z > c.top_z1 + ERR
      && pos.z < c.top_z2 - ERR
      && r > c.r_out - 1.0 + ERR
      && self.output_ps.in_ring(proj, r)
    {
      return c.part_top;
    }

    if z > c.top_z1 + ERR
      && z < c.top_z2 + 2.0 - ERR
      && r > c.carrier_r - 1.0 + ERR
      && r < c.carrier_r + 1.0 - ERR
    {
      return c.part_top;
    }

    if z > c.bottom_z1 - 2.0 + ERR
      && z < c.bottom_z2 - ERR
      && r > c.r_in + ERR
      && r < c.r_in + 2.0 - ERR
    {
      return c.part_bottom;
    }

    if r < b.ring.r_out - ERR
      && r > b.carrier.r_out - 2.0 + ERR
      && (r > b.carrier.r_out + ERR || clutch::in6(proj))
      && z > b.carrier.bottom_z1 - 2.0 - GAP + ERR
      && z < b.carrier.bottom_z1 - GAP - ERR
    {
      return b.ring.part;
    }

    match self.output_ps.get_part(proj, z, r) {
      PawlSystemResult::None => {}
      PawlSystemResult::In => return cops.part_in,
      PawlSystemResult::Out => {
        if
        //z < cops.z2 - 0.5 - SPRING_W - ERR &&
        clutch::in_tr(proj, r, a, self.output_ps.r_out) {
          return cops.part_out;
        }
      }
      PawlSystemResult::Pawl(p) => return cops.part_pawl + p as PartIndex,
    }

    0
  }

  fn match_block(
    &self,
    proj: points2d::Point,
    z: f32,
    r: f32,
    a: f32,
    pos: Point,
    b: &config::Block,
    near_axle: &mut bool,
  ) -> PartIndex {
    *near_axle = false;
    if z < b.carrier.bottom_z1 - 2.0 - ERR - GAP || z > b.carrier.top_z2 + ERR {
      return 0;
    }

    if r > AXLE_BIG_R + ERR
      && clutch::out_tr(proj, r, a, b.sun.r_in)
      && b.sun.profile.inside_out_gear(r, a, z - b.sun.z1, b.sun.z2 - b.sun.z1)
    {
      return b.sun.part;
    }

    if r < b.ring.r_out - ERR && r > b.ring.profile.r_in + ERR {
      let z1 = b.carrier.bottom_z1 - 2.0 - GAP;
      let r = r + f32::max(0.0, b.ring.z1 - z);
      if b.ring.profile.inside_in_gear(r, a, z - z1, b.ring.z2 - z1) {
        return b.ring.part;
      }
    }

    let mut sat_dist = f32::INFINITY;
    for i in 0..4 {
      let cr = b.carrier.carrier_r;
      let sat_c = points2d::Point::from_angle(i as f32 * PI * 2.0 / 4.0).scale(cr);
      let dp = proj - sat_c;
      let r = dp.len();
      sat_dist = f32::min(sat_dist, r);
      let a = f32::atan2(dp.y, dp.x);
      let phase =
        (b.sat.profile.z * 0.5 + 0.5 + (b.sun.profile.z + b.sat.profile.z) * 0.25 * i as f32)
          .fract();

      if r > b.carrier.axle_r + ERR + GAP
        && b.sat.profile.inside_out_gear(
          r,
          a - phase * 2.0 * PI / b.sat.profile.z,
          z - b.sat.z1,
          b.sat.z2 - b.sat.z1,
        )
      {
        return b.sat.part + i;
      }

      if r > b.carrier.axle_r + ERR + GAP
        && r < b.carrier.axle_r + 2.0 - ERR
        && z > b.carrier.bottom_z2 + ERR + GAP
        && z < b.carrier.top_z1 - ERR - GAP
      {
        return b.sat.part + i;
      }

      if z > b.carrier.bottom_z1 + ERR && z < b.carrier.top_z2 - ERR && r < b.carrier.axle_r - ERR {
        return b.carrier.part_sat_axle + i;
      }

      if z > b.carrier.bottom_z1 - ERR && z < b.carrier.top_z2 + ERR && r < b.carrier.axle_r + ERR {
        *near_axle = true;
      }
    }

    if z > b.carrier.bottom_z1 + ERR
      && z < b.carrier.top_z2 - ERR
      && r > b.carrier.r_out - 5.0 + ERR
      && r < b.carrier.r_out - 2.0 - ERR
      && sat_dist > b.sat.profile.r_out + 1.0 + ERR
    {
      if sat_dist > b.sat.profile.r_out + 3.0 + ERR
        || z > b.carrier.bottom_z2 + ERR && z < b.carrier.top_z1 - ERR
      {
        let mut bd = 0;
        let mut bv = 0.0;

        for i in 0..4 {
          let conn_c = points2d::Point::from_angle((i as f32 + 0.5) * PI * 2.0 / 4.0);
          let v = points2d::dot(proj, conn_c);
          if v > bv {
            bd = i;
            bv = v;
          }
        }

        return b.carrier.part_conn + bd as PartIndex;
      }
    }

    if (r < b.carrier.r_out - 5.0 - ERR
      || r > b.carrier.r_out - 2.0 + ERR
      || sat_dist < b.sat.profile.r_out + 3.0 - ERR)
      && sat_dist > b.carrier.axle_r + ERR
    {
      if z > b.carrier.bottom_z1 + ERR
        && z < b.carrier.bottom_z2 - ERR
        && r > b.carrier.r_in + ERR
        && r < b.carrier.r_out - ERR
      {
        return b.carrier.part_bottom;
      }

      if z > b.carrier.top_z1 + ERR
        && z < b.carrier.top_z2 - ERR
        && r > b.carrier.r_in + ERR
        && r < b.carrier.r_out - ERR
      {
        return b.carrier.part_top;
      }
    }

    0
  }

  fn match_inner_clutch(
    &self,
    proj: points2d::Point,
    z: f32,
    r: f32,
    a: f32,
    pos: Point,
  ) -> PartIndex {
    let config = &self.config;
    let c = &config.inner_clutch;

    if z > c.top_z1 + ERR + GAP * 0.5
      && z < c.top_z2 - ERR
      && (r > c.r_in_stable + ERR || r > c.r_in_stable - 2.0 - GAP + ERR && clutch::out6gap(proj))
      && r < c.r_out_stable - ERR
    {
      return c.part_top_stable;
    }

    if (z > c.top_z1 + 1.0 + ERR
      || z > c.top_z1 - 1.0 + ERR && clutch::in6diag(proj, (c.top_z1 + 1.0 + ERR - z), a))
      && z < c.top_z2 - ERR - 1.5
      && r > c.r_in_shifting + ERR
      && (r < c.r_out_shifting - ERR
        || r < c.r_out_shifting + 2.0 + GAP - ERR && clutch::in6gap(proj))
    {
      return c.part_top_shifting;
    }

    if z > c.bottom_z1 - 2.0 - GAP + ERR
      && z < c.bottom_z2 - ERR - GAP * 0.5
      && (r > c.r_in_stable + ERR || r > c.r_in_stable - 2.0 - GAP + ERR && clutch::out6gap(proj))
      && r < c.r_out_stable - ERR
    {
      return c.part_bottom_stable;
    }

    if z > c.bottom_z1 + ERR + 1.5
      && (z < c.bottom_z2 - 1.0 - ERR
        || z < c.bottom_z2 + 1.0 - ERR
          && clutch::in6diag(proj.conj(), (z - c.bottom_z2 - ERR + 1.0), -a))
      && r > c.r_in_shifting + ERR
      && (r < c.r_out_shifting - ERR
        || r < c.r_out_shifting + 2.0 + GAP - ERR && clutch::in6gap(proj))
    {
      return c.part_bottom_shifting;
    }

    if z > c.bottom_z2 - 2.0 + ERR
      && z < c.bottom_z2 - GAP * 0.5 - ERR
      && r > c.r_in_stable + ERR
      && r < c.r_out_stable + GAP + 2.0 - ERR
    {
      return c.part_bottom_stable;
    }

    if z > c.bottom_z2 - 2.0 + ERR
      && z < config.block1.carrier.bottom_z1 - GAP - ERR
      && r > c.r_out_stable + GAP + ERR
      && r < c.r_out_stable + GAP + 2.0 - ERR
    {
      return c.part_bottom_stable;
    }

    match self.inner_ps.get_part(proj, z, r) {
      PawlSystemResult::None => {}
      PawlSystemResult::In => return config.inner_ps.part_in,
      PawlSystemResult::Out => return config.inner_ps.part_out,
      PawlSystemResult::Pawl(p) => return config.inner_ps.part_pawl + p as PartIndex,
    }

    0
  }

  fn match_outer_clutch(
    &self,
    proj: points2d::Point,
    z: f32,
    r: f32,
    a: f32,
    pos: Point,
  ) -> PartIndex {
    let config = &self.config;
    let c = &config.houtput_ps;
    let za = z - config.axle.clutch2_z;

    match self.houtput_ps.get_part(proj, z, r) {
      PawlSystemResult::None => {}
      PawlSystemResult::In => {
        if za < -0.5 - ERR + GAP || za < 1.5 - ERR + GAP && clutch::in6diag(proj, za + 0.5 - GAP, a)
        {
          return config.houtput_ps.part_in;
        }
      }
      PawlSystemResult::Out => {
        if clutch::in_tr(proj, r, a, self.houtput_ps.r_out) {
          return config.houtput_ps.part_out;
        }
      }
      PawlSystemResult::Pawl(p) => return config.houtput_ps.part_pawl + p as PartIndex,
    }

    let acf = AlongClutch::center_to_clutch_part_far();
    let pipe_in = config.inner_clutch.r_in_shifting + 2.0 + GAP;
    let pipe_out = config.inner_clutch.r_in_shifting + 4.0 + GAP;

    if za > -acf - 1.0 + ERR
      && za < acf + 1.0 - ERR
      && r > 10.0 + GAP + ERR
      && r < config.inner_clutch.r_out_stable - ERR
      && (r < pipe_in - GAP - ERR || r > pipe_out + GAP + ERR || clutch::in_long_cut(proj))
    {
      if za < -acf - ERR {
        return config.axle.part_outer_clutch_bottom_spring;
      }
      if za < -ERR && (za > -acf + ERR && r < pipe_out - ERR || za > -1.5 + ERR) {
        return config.axle.part_outer_clutch_bottom_hard;
      }
      if za > ERR && (za < acf - ERR && r < pipe_out - ERR || za < 1.5 - ERR) {
        return config.axle.part_outer_clutch_top_hard;
      }
      if za > acf + ERR {
        return config.axle.part_outer_clutch_top_spring;
      }
    }

    if za > -acf + ERR + GAP
      && za < -1.5 - ERR - GAP
      && r > pipe_out + ERR + GAP
      && self.houtput_ps.in_ring(proj, r)
    {
      return config.houtput_ps.part_in;
    }

    if za > -acf + ERR + GAP
      && (za < -0.5 - ERR + GAP || za < 1.5 - ERR + GAP && clutch::in6diag(proj, za + 0.5 - GAP, a))
      && r > pipe_out + 2.0 + ERR + GAP * 2.0
      && self.houtput_ps.in_ring(proj, r)
    {
      return config.houtput_ps.part_in;
    }

    if za > 1.5 + ERR + GAP
      && za < acf - ERR - GAP
      && r > pipe_out + ERR + GAP
      && r < pipe_out + 4.0 - ERR + GAP * 2.0
    {
      return config.inner_ps.part_out + 1;
    }

    if (za > 1.5 + ERR + GAP
      || za > -0.5 + ERR + GAP && clutch::in6diag(proj.conj(), 1.5 + GAP - za, -a))
      && (z < config.inner_clutch.bottom_z2 - 4.0 - 1.5 - GAP * 2.0 - ERR
        || z < config.inner_clutch.bottom_z2 - 2.0 - 1.5 - GAP * 2.0 - ERR && clutch::in6(proj))
      && r > pipe_out + 2.0 + ERR + GAP * 2.0
      && r < pipe_out + 4.0 - ERR + GAP * 2.0
    {
      return config.inner_ps.part_out + 1;
    }

    if z > config.inner_clutch.bottom_z2 - 4.0 - 1.5 - GAP * 2.0 + ERR
      && z < config.inner_clutch.bottom_z2 - 2.0 - 1.5 - GAP * 2.0 - ERR
      && (r > pipe_out + 4.0 + ERR + GAP * 2.0
        || r > pipe_out + 2.0 + ERR + GAP * 2.0 && clutch::out6(proj))
      && r < self.inner_ps.r_out - ERR
    {
      return config.inner_ps.part_out;
    }

    0
  }

  fn match_left_side(
    &self,
    proj: points2d::Point,
    z: f32,
    r: f32,
    a: f32,
    pos: Point,
  ) -> PartIndex {
    let config = &self.config;
    let t = &config.traction;

    let br = LEFT_BEAR.d_in * 0.5;

    if z > t.traction_z1 + ERR && z < t.traction_z2 - ERR {
      if (r > br - GAP + ERR || r > AXLE_F + ERR && clutch::out_tr(proj, r, a, br - GAP))
        && r < AXLE_F + 10.0 - ERR
      {
        return t.part_traction;
      }
      if r > br + 4.0 + ERR
        && proj.x > 0.0
        && proj.x < 80.0 - ERR
        && proj.y.abs() < (AXLE_F + 10.0) / (1.0 + proj.x * 0.02) - ERR
      {
        return t.part_traction;
      }
    }

    if z < t.traction_z1 - ERR && z > t.bear_z2 + ERR && r > br - GAP + ERR && r < br + 2.0 - ERR {
      return t.part_bear_keeper;
    }

    if z > t.bear_z1 + ERR
      && z < t.bear_z2 - ERR
      && r > LEFT_BEAR.d_in * 0.5 + GAP + ERR
      && r < LEFT_BEAR.d_out * 0.5 - ERR
    {
      return t.part_big_bear;
    }

    let br = LEFT_BEAR.d_out * 0.5;
    let real_bot = config.block2.carrier.top_z2 + GAP;

    let z_disk = OLD * 0.5 - DISK_PLANE_TO_DROPOUT;
    let mut dist_to_dick_screw = f32::INFINITY;

    if z > z_disk - DISC_SCREW_LEN - ERR - 2.0 && z < z_disk + ERR {
      for i in 0..6 {
        let a =
          points2d::Point::from_angle(i as f32 * 2.0 * PI / 6.0).scale(DICK_BOLT_DIST_FROM_AXLE);
        dist_to_dick_screw = f32::min(dist_to_dick_screw, (proj - a).len());
      }
    }

    if z > z_disk - DISC_SCREW_LEN - ERR && dist_to_dick_screw < DISC_HOLE_D * 0.5 + ERR {
      return 0;
    }

    let r_disk_req = DICK_BOLT_DIST_FROM_AXLE + DISC_HOLE_D * 0.5 + 2.0;
    let r_disk_req_in = DICK_BOLT_DIST_FROM_AXLE - DISC_HOLE_D * 0.5 - 2.0;

    if z > floor01(z_disk - DISC_SCREW_LEN - 1.0) + ERR
      && z < z_disk - ERR
      && r > r_disk_req_in + ERR
      && r < r_disk_req - ERR
    {
      return t.part_cup;
    }

    if z > t.bear_z1 - 2.0 + ERR && z < t.bear_z2 - ERR && r > br + ERR && r < br + 2.0 - ERR {
      return t.part_cup;
    }

    if z > t.bear_z1 - 2.0 + ERR && z < t.bear_z1 - ERR && r > br - 2.0 + ERR && r < br + 2.0 - ERR
    {
      return t.part_cup;
    }

    if z > t.cup_z1 + ERR && z < t.cup_z2 - ERR && r > t.cup_r - 2.0 + ERR && r < t.cup_r - ERR {
      return t.part_cup;
    }

    if z > t.bear_z1 - 2.0 + ERR && z < z_disk - ERR && r > br + ERR && r < r_disk_req - ERR {
      return t.part_cup;
    }

    if r > r_disk_req - 2.0 + ERR && r < t.cup_r - ERR && z < z_disk - ERR {
      let l =
        z_disk - 1.5 + (r - r_disk_req) / (t.cup_r - 4.0 - r_disk_req) * (t.cup_z2 + 1.5 - z_disk);
      if z > l - 0.7 + ERR && z < l + 0.7 - ERR {
        return t.part_cup;
      }
    }

    0
  }

  fn match_corpus(&self, proj: points2d::Point, z: f32, r: f32, a: f32, pos: Point) -> PartIndex {
    let config = &self.config;
    let i = &config.input;
    let bro = BIG_BEAR.d_out * 0.5;
    let part = config.part_corpus;

    if r < bro + 2.0 - ERR
      && z < i.bbear_z2 + 2.0 - ERR
      && r > bro - 2.0 + ERR
      && z > i.bbear_z2 + ERR
    {
      return part;
    }

    let zrh = r - (self.output_ps.r_out + 1.0);
    let zrh = f32::max(zrh, (r - z) - ((self.output_ps.r_out + 1.0) - self.output_ps.oz1));
    let zrh = f32::min(zrh, r - (config.block2.ring.r_out + 1.5));
    let zrh = f32::max(
      zrh,
      (r - z) - ((config.block2.ring.r_out + 1.5) - (config.block1.carrier.bottom_z1 - 2.5)),
    );
    let zrh = f32::min(zrh, r - (self.inner_ps.r_out + 1.5));
    let zrh = f32::max(zrh, (r - z) - ((self.houtput_ps.r_out + 1.5) - (self.houtput_ps.oz1)));
    let zrh = f32::min(zrh, r - (bro + 1.0));

    if z > self.output_ps.oz1 - 2.0 + ERR
      && z < self.output_ps.oz2 - ERR
      && r > self.output_ps.r_out - 1.0 + ERR
      && r < self.output_ps.r_out + 2.0 - ERR
      && clutch::out_tr(proj, r, a, self.output_ps.r_out)
      && zrh < 1.0 - ERR
    {
      return part;
    }

    if z > self.output_ps.oz1 - 3.0 + ERR
      && z < self.output_ps.oz1 - ERR
      && r > self.output_ps.r_out - 2.0 + ERR
      && r < self.output_ps.r_out + 2.0 - ERR
      && zrh < 1.0 - ERR
    {
      return part;
    }

    if z > self.houtput_ps.oz1 - 2.0 + ERR
      && z < self.houtput_ps.oz2 - ERR
      && r > self.houtput_ps.r_out - 1.0 + ERR
      && r < self.houtput_ps.r_out + 2.0 - ERR
      && clutch::out_tr(proj, r, a, self.houtput_ps.r_out)
      && zrh < 1.0 - ERR
    {
      return part;
    }

    if z > self.houtput_ps.oz1 - 3.0 + ERR
      && z < self.houtput_ps.oz1 - ERR
      && r > self.houtput_ps.r_out - 2.0 + ERR
      && r < self.houtput_ps.r_out + 2.0 - ERR
      && zrh < 1.0 - ERR
    {
      return part;
    }

    if z > i.bbear_z1 + ERR
      && z < self.output_ps.oz2 + 6.0 - ERR
      && r > bro - 1.0 + ERR
      && r < self.output_ps.r_out + 2.0 - ERR
      && zrh.abs() < 1.0 - ERR
    {
      return part;
    }

    if z > self.output_ps.z1 + ERR
      && z < self.output_ps.z1 + 5.0 - ERR
      && r > self.output_ps.r_out + 1.0
      && r < self.output_ps.r_out + 3.0
      && clutch::in_tr(proj, r, a, self.output_ps.r_out + 3.0)
    {
      return part;
    }

    if z > self.output_ps.z1 + 0.5 + ERR
      && z < self.output_ps.z1 + 4.5 - ERR
      && r > self.output_ps.r_out + 2.0 + ERR
      && r < self.output_ps.r_out + 12.0 - ERR
      && clutch::out_tr(proj, r, a, self.output_ps.r_out + 3.0)
    {
      for i in 0..18 {
        let a = points2d::Point::from_angle((i as f32 + 0.5) * 2.0 * PI / 18.0)
          .scale(self.output_ps.r_out + 7.0);
        if (proj - a).len() < 1.25 + ERR {
          return 0;
        }
      }

      return part + 1;
    }

    if z > i.bbear_z2 - 5.0 + ERR
      && z < i.bbear_z2 - ERR
      && r > bro + 1.0
      && r < bro + 3.0
      && clutch::in_tr(proj, r, a, bro + 3.0)
    {
      return part;
    }

    if z > i.bbear_z2 - 4.5 + ERR
      && z < i.bbear_z2 - 0.5 - ERR
      && r > bro + 2.0 + ERR
      && r < bro + 15.0 - ERR
      && clutch::out_tr(proj, r, a, bro + 3.0)
    {
      for i in 0..18 {
        let a = points2d::Point::from_angle(i as f32 * 2.0 * PI / 18.0).scale(bro + 9.0);
        if (proj - a).len() < 1.25 + ERR {
          return 0;
        }
      }
      let stage = 2.0 * PI / 18.0;
      if r > bro + 9.0 - 1.25 - ERR
        && r < bro + 9.0 + 1.25 + ERR
        && a.rem_euclid(stage * 2.0) < stage
      {
        return 0;
      }

      for i in 0..9 {
        let a =
          points2d::Point::from_angle((i as f32 * 2.0 + 0.5) * 2.0 * PI / 18.0).scale(bro + 9.0);
        if (proj - a).len() < 2.5 + ERR {
          return 0;
        }
      }

      return part + 2;
    }

    0
  }

  pub fn get_part_index(&self, pos: Point) -> PartIndex {
    if pos.x.abs() > 95.0 || pos.y.abs() > 95.0 || pos.z.abs() > 95.0 {
      return 0;
    }

    //let pos = Point { x : pos.z, y: pos.x, z: pos.y };

    if pos.x > 0.0 && pos.y < 0.0 {
      //return 0;
    }

    let proj = xy(pos);
    let r = proj.len();
    let a = f32::atan2(proj.y, proj.x);

    let index = 0;

    let index = self.match_right_side(proj, pos.z, r, a, pos);
    if index != 0 {
      return index;
    }

    let index = self.match_block1(proj, pos.z, r, a, pos);
    if index != 0 {
      return index;
    }

    let index = self.match_block2(proj, pos.z, r, a, pos);
    if index != 0 {
      return index;
    }

    let index = self.match_inner_clutch(proj, pos.z, r, a, pos);
    if index != 0 {
      return index;
    }

    let index = self.match_outer_clutch(proj, pos.z, r, a, pos);
    if index != 0 {
      return index;
    }

    let index = self.match_axle(proj, pos.z, r, a, pos);
    if index != 0 {
      if index == self.config.axle.part_axle {
        if proj.y > ERR {
          return index;
        } else if proj.y < -ERR {
          return index + 1;
        } else {
          return 0;
        }
      }
      return index;
    }

    let index = self.match_left_side(proj, pos.z, r, a, pos);
    if index != 0 {
      return index;
    }
    let index = self.match_corpus(proj, pos.z, r, a, pos);
    if index != 0 {
      return index;
    }
    //  let index = self.match_stand(proj, pos.z, r, a, pos);
    if index != 0 {
      return index;
    }

    return 0;
  }

  pub fn get_height(&self, current_normal: usize) -> f32 {
    0.6
  }

  pub fn get_count(&self, current_normal: usize) -> usize {
    1
  }

  pub fn faces(&self) -> usize {
    self.sections.len()
  }

  pub fn get_name(&self, current_normal: usize) -> Option<String> {
    let s = &self.sections[current_normal];
    Some(s.name.clone())
  }

  pub fn get_sticker_index(&self, pos: crate::points2d::Point, current_normal: usize) -> PartIndex {
    let s = &self.sections[current_normal];
    match s.kind {
      SectionKind::Sweep(r) => {
        if pos.x.abs() > 80.0 {
          return 0;
        }
        let p = crate::points2d::Point::from_angle(pos.x / r).scale(r);
        let p = Point { x: p.x, y: p.y, z: pos.y };
        self.get_part_index(p)
      }
      SectionKind::X => {
        let p = Point { x: 0.0, y: pos.x, z: pos.y };
        self.get_part_index(p)
      }
      SectionKind::Y => {
        let p = Point { x: pos.x, y: 0.0, z: pos.y };
        self.get_part_index(p)
      }
      SectionKind::Z(z) => {
        let p = Point { x: pos.x, y: pos.y, z };
        self.get_part_index(p)
      }
    }
  }

  pub fn get_quality() -> usize {
    392
  }

  pub fn get_size() -> f32 {
    200.0
  }
}
