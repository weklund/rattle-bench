pub fn mix_301(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(318);
    acc = helper_301_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6117);
    acc = helper_301_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6118);
    acc = helper_301_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6119);
    acc = helper_301_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6120);
    acc = helper_301_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6121);
    acc = helper_301_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6122);
    acc = helper_301_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6123);
    acc = helper_301_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6124);
    acc = helper_301_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6125);
    acc = helper_301_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6126);
    acc = helper_301_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6127);
    acc = helper_301_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6128);
    acc = helper_301_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6129);
    acc = helper_301_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6130);
    acc = helper_301_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6131);
    acc = helper_301_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6132);
    acc = helper_301_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6133);
    acc = helper_301_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6134);
    acc = helper_301_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6135);
    acc = helper_301_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6136);
    acc = helper_301_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6137);
    acc = helper_301_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6138);
    acc = helper_301_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6139);
    acc = helper_301_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6140);
    acc = helper_301_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6141);
    acc = helper_301_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6142);
    acc = helper_301_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6143);
    acc = helper_301_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6144);
    acc = helper_301_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6145);
    acc = helper_301_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6146);
    acc = helper_301_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6147);
    acc = helper_301_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6148);
    acc = helper_301_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6149);
    acc = helper_301_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6150);
    acc = helper_301_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6151);
    acc = helper_301_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6152);
    acc
}

pub fn helper_301_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(301);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9331)
}

pub fn helper_301_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(302);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9332)
}

pub fn helper_301_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(303);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9333)
}

pub fn helper_301_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(304);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9334)
}

pub fn helper_301_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(305);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9335)
}

pub fn helper_301_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(306);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9336)
}

pub fn helper_301_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(307);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9337)
}

pub fn helper_301_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(308);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9338)
}

pub fn helper_301_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(309);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9339)
}

pub fn helper_301_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(310);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9340)
}

pub fn helper_301_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(311);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9341)
}

pub fn helper_301_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(312);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9342)
}

pub fn helper_301_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(313);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9343)
}

pub fn helper_301_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(314);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9344)
}

pub fn helper_301_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(315);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9345)
}

pub fn helper_301_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(316);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9346)
}

pub fn helper_301_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(317);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9347)
}

pub fn helper_301_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(318);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9348)
}

pub fn helper_301_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(319);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9349)
}

pub fn helper_301_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(320);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9350)
}

pub fn helper_301_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(321);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9351)
}

pub fn helper_301_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(322);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9352)
}

pub fn helper_301_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(323);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9353)
}

pub fn helper_301_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(324);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9354)
}

pub fn helper_301_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(325);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9355)
}

pub fn helper_301_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(326);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9356)
}

pub fn helper_301_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(327);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9357)
}

pub fn helper_301_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(328);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9358)
}

pub fn helper_301_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(329);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9359)
}

pub fn helper_301_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(330);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9360)
}

pub fn helper_301_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(331);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9361)
}

pub fn helper_301_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(332);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9362)
}

pub fn helper_301_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(333);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9363)
}

pub fn helper_301_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(334);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9364)
}

pub fn helper_301_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(335);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9365)
}

pub fn helper_301_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(336);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9366)
}
