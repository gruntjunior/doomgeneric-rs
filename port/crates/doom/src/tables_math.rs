//! Angles and slopes (tables.c SlopeDiv, r_main.c R_PointToAngle2, p_maputl.c P_AproxDistance).

use crate::m_fixed::Fixed;
use crate::tables::TANTOANGLE;

pub const SLOPERANGE: u32 = 2048;
pub const ANG90: u32 = 0x4000_0000;
pub const ANG180: u32 = 0x8000_0000;
pub const ANG270: u32 = 0xc000_0000;

/// `ANGLETOFINESHIFT` (tables.h): angle bits to drop to index the fine tables.
pub const ANGLETOFINESHIFT: i32 = 19;
/// `FINEANGLES` / `FINEMASK` (tables.h).
pub const FINEANGLES: i32 = 8192;
pub const FINEMASK: i32 = FINEANGLES - 1;
/// `ANG45` / `ANG1` / `ANG60` / `ANG5` (tables.h, p_user.c).
pub const ANG45: u32 = 0x2000_0000;
pub const ANG1: u32 = ANG45 / 45;
pub const ANG60: u32 = ANG180 / 3;
pub const ANG5: u32 = ANG90 / 18;

/// `finesine[i]` (tables.c): `FINESINE[i]`, i in 0..FINEANGLES.
#[inline]
pub fn finesine(i: i32) -> i32 {
    crate::tables::FINESINE[(i as usize) & (FINEMASK as usize)]
}

/// `finecosine[i]` (tables.c): `&finesine[FINEANGLES/4]`, i.e. `FINESINE[2048+i]`.
#[inline]
pub fn finecosine(i: i32) -> i32 {
    crate::tables::FINESINE[(FINEANGLES / 4) as usize + (i as usize & (FINEMASK as usize))]
}

pub fn slope_div(num: u32, den: u32) -> u32 {
    if den < 512 {
        return SLOPERANGE;
    }
    let ans = (num << 3) / (den >> 8);
    if ans <= SLOPERANGE { ans } else { SLOPERANGE }
}

fn tan(num: Fixed, den: Fixed) -> u32 {
    TANTOANGLE[slope_div(num as u32, den as u32) as usize]
}

/// `R_PointToAngle2`: the angle from (x1, y1) to (x2, y2).
pub fn point_to_angle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> u32 {
    let mut x = x2.wrapping_sub(x1);
    let mut y = y2.wrapping_sub(y1);
    if x == 0 && y == 0 {
        return 0;
    }
    if x >= 0 {
        if y >= 0 {
            if x > y {
                tan(y, x)
            } else {
                (ANG90 - 1).wrapping_sub(tan(x, y))
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                tan(y, x).wrapping_neg()
            } else {
                ANG270.wrapping_add(tan(x, y))
            }
        }
    } else {
        x = x.wrapping_neg();
        if y >= 0 {
            if x > y {
                (ANG180 - 1).wrapping_sub(tan(y, x))
            } else {
                ANG90.wrapping_add(tan(x, y))
            }
        } else {
            y = y.wrapping_neg();
            if x > y {
                ANG180.wrapping_add(tan(y, x))
            } else {
                (ANG270 - 1).wrapping_sub(tan(x, y))
            }
        }
    }
}

/// `P_AproxDistance`.
pub fn aprox_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy {
        dx.wrapping_add(dy).wrapping_sub(dx >> 1)
    } else {
        dx.wrapping_add(dy).wrapping_sub(dy >> 1)
    }
}
