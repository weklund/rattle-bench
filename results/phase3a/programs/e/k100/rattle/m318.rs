pub fn mix_318(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(335);
    acc = helper_318_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6406);
    acc = helper_318_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6407);
    acc = helper_318_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6408);
    acc = helper_318_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6409);
    acc = helper_318_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6410);
    acc = helper_318_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6411);
    acc = helper_318_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6412);
    acc = helper_318_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6413);
    acc = helper_318_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6414);
    acc = helper_318_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6415);
    acc = helper_318_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6416);
    acc = helper_318_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6417);
    acc = helper_318_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6418);
    acc = helper_318_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6419);
    acc = helper_318_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6420);
    acc = helper_318_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6421);
    acc = helper_318_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6422);
    acc = helper_318_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6423);
    acc = helper_318_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6424);
    acc = helper_318_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6425);
    acc = helper_318_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6426);
    acc = helper_318_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6427);
    acc = helper_318_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6428);
    acc = helper_318_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6429);
    acc = helper_318_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6430);
    acc = helper_318_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6431);
    acc = helper_318_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6432);
    acc = helper_318_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6433);
    acc = helper_318_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6434);
    acc = helper_318_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6435);
    acc = helper_318_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6436);
    acc = helper_318_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6437);
    acc = helper_318_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6438);
    acc = helper_318_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6439);
    acc = helper_318_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6440);
    acc = helper_318_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6441);
    acc
}

pub fn helper_318_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(318);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9858)
}

pub fn helper_318_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(319);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9859)
}

pub fn helper_318_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(320);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9860)
}

pub fn helper_318_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(321);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9861)
}

pub fn helper_318_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(322);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9862)
}

pub fn helper_318_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(323);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9863)
}

pub fn helper_318_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(324);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9864)
}

pub fn helper_318_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(325);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9865)
}

pub fn helper_318_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(326);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9866)
}

pub fn helper_318_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(327);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9867)
}

pub fn helper_318_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(328);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9868)
}

pub fn helper_318_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(329);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9869)
}

pub fn helper_318_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(330);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9870)
}

pub fn helper_318_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(331);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9871)
}

pub fn helper_318_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(332);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9872)
}

pub fn helper_318_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(333);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9873)
}

pub fn helper_318_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(334);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9874)
}

pub fn helper_318_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(335);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9875)
}

pub fn helper_318_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(336);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9876)
}

pub fn helper_318_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(337);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9877)
}

pub fn helper_318_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(338);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9878)
}

pub fn helper_318_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(339);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9879)
}

pub fn helper_318_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(340);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9880)
}

pub fn helper_318_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(341);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9881)
}

pub fn helper_318_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(342);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9882)
}

pub fn helper_318_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(343);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9883)
}

pub fn helper_318_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(344);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9884)
}

pub fn helper_318_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(345);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9885)
}

pub fn helper_318_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(346);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9886)
}

pub fn helper_318_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(347);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9887)
}

pub fn helper_318_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(348);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9888)
}

pub fn helper_318_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(349);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9889)
}

pub fn helper_318_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(350);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9890)
}

pub fn helper_318_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(351);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9891)
}

pub fn helper_318_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(352);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9892)
}

pub fn helper_318_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(353);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9893)
}
