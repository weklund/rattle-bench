pub fn mix_204(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(221);
    acc = helper_204_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4468);
    acc = helper_204_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4469);
    acc = helper_204_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4470);
    acc = helper_204_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4471);
    acc = helper_204_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4472);
    acc = helper_204_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4473);
    acc = helper_204_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4474);
    acc = helper_204_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4475);
    acc = helper_204_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4476);
    acc = helper_204_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4477);
    acc = helper_204_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4478);
    acc = helper_204_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4479);
    acc = helper_204_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4480);
    acc = helper_204_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4481);
    acc = helper_204_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4482);
    acc = helper_204_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4483);
    acc = helper_204_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4484);
    acc = helper_204_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4485);
    acc = helper_204_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4486);
    acc = helper_204_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4487);
    acc = helper_204_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4488);
    acc = helper_204_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4489);
    acc = helper_204_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4490);
    acc = helper_204_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4491);
    acc = helper_204_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4492);
    acc = helper_204_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4493);
    acc = helper_204_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4494);
    acc = helper_204_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4495);
    acc = helper_204_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4496);
    acc = helper_204_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4497);
    acc = helper_204_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4498);
    acc = helper_204_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4499);
    acc = helper_204_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4500);
    acc = helper_204_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4501);
    acc = helper_204_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4502);
    acc = helper_204_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4503);
    acc
}

pub fn helper_204_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(204);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6324)
}

pub fn helper_204_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(205);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6325)
}

pub fn helper_204_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(206);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6326)
}

pub fn helper_204_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(207);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6327)
}

pub fn helper_204_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(208);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6328)
}

pub fn helper_204_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(209);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6329)
}

pub fn helper_204_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(210);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6330)
}

pub fn helper_204_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(211);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6331)
}

pub fn helper_204_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(212);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6332)
}

pub fn helper_204_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(213);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6333)
}

pub fn helper_204_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(214);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6334)
}

pub fn helper_204_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(215);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6335)
}

pub fn helper_204_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(216);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6336)
}

pub fn helper_204_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(217);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6337)
}

pub fn helper_204_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(218);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6338)
}

pub fn helper_204_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(219);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6339)
}

pub fn helper_204_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(220);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6340)
}

pub fn helper_204_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(221);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6341)
}

pub fn helper_204_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(222);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6342)
}

pub fn helper_204_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(223);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6343)
}

pub fn helper_204_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(224);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6344)
}

pub fn helper_204_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(225);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6345)
}

pub fn helper_204_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(226);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6346)
}

pub fn helper_204_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(227);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6347)
}

pub fn helper_204_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(228);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6348)
}

pub fn helper_204_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(229);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6349)
}

pub fn helper_204_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(230);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6350)
}

pub fn helper_204_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(231);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6351)
}

pub fn helper_204_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(232);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6352)
}

pub fn helper_204_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(233);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6353)
}

pub fn helper_204_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(234);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6354)
}

pub fn helper_204_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(235);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6355)
}

pub fn helper_204_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(236);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6356)
}

pub fn helper_204_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(237);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6357)
}

pub fn helper_204_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(238);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6358)
}

pub fn helper_204_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(239);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6359)
}
