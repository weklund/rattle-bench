pub fn mix_305(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(322);
    acc = helper_305_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6185);
    acc = helper_305_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6186);
    acc = helper_305_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6187);
    acc = helper_305_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6188);
    acc = helper_305_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6189);
    acc = helper_305_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6190);
    acc = helper_305_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6191);
    acc = helper_305_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6192);
    acc = helper_305_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6193);
    acc = helper_305_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6194);
    acc = helper_305_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6195);
    acc = helper_305_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6196);
    acc = helper_305_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6197);
    acc = helper_305_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6198);
    acc = helper_305_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6199);
    acc = helper_305_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6200);
    acc = helper_305_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6201);
    acc = helper_305_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6202);
    acc = helper_305_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6203);
    acc = helper_305_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6204);
    acc = helper_305_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6205);
    acc = helper_305_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6206);
    acc = helper_305_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6207);
    acc = helper_305_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6208);
    acc = helper_305_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6209);
    acc = helper_305_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6210);
    acc = helper_305_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6211);
    acc = helper_305_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6212);
    acc = helper_305_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6213);
    acc = helper_305_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6214);
    acc = helper_305_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6215);
    acc = helper_305_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6216);
    acc = helper_305_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6217);
    acc = helper_305_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6218);
    acc = helper_305_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6219);
    acc = helper_305_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6220);
    acc
}

pub fn helper_305_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(305);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9455)
}

pub fn helper_305_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(306);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9456)
}

pub fn helper_305_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(307);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9457)
}

pub fn helper_305_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(308);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9458)
}

pub fn helper_305_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(309);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9459)
}

pub fn helper_305_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(310);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9460)
}

pub fn helper_305_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(311);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9461)
}

pub fn helper_305_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(312);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9462)
}

pub fn helper_305_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(313);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9463)
}

pub fn helper_305_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(314);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9464)
}

pub fn helper_305_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(315);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9465)
}

pub fn helper_305_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(316);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9466)
}

pub fn helper_305_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(317);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9467)
}

pub fn helper_305_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(318);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9468)
}

pub fn helper_305_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(319);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9469)
}

pub fn helper_305_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(320);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9470)
}

pub fn helper_305_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(321);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9471)
}

pub fn helper_305_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(322);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9472)
}

pub fn helper_305_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(323);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9473)
}

pub fn helper_305_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(324);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9474)
}

pub fn helper_305_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(325);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9475)
}

pub fn helper_305_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(326);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9476)
}

pub fn helper_305_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(327);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9477)
}

pub fn helper_305_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(328);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9478)
}

pub fn helper_305_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(329);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9479)
}

pub fn helper_305_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(330);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9480)
}

pub fn helper_305_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(331);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9481)
}

pub fn helper_305_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(332);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9482)
}

pub fn helper_305_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(333);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9483)
}

pub fn helper_305_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(334);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9484)
}

pub fn helper_305_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(335);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9485)
}

pub fn helper_305_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(336);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9486)
}

pub fn helper_305_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(337);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9487)
}

pub fn helper_305_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(338);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9488)
}

pub fn helper_305_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(339);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9489)
}

pub fn helper_305_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(340);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9490)
}
