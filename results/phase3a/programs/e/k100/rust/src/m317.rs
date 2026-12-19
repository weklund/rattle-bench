pub fn mix_317(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(334);
    acc = helper_317_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6389);
    acc = helper_317_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6390);
    acc = helper_317_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6391);
    acc = helper_317_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6392);
    acc = helper_317_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6393);
    acc = helper_317_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6394);
    acc = helper_317_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6395);
    acc = helper_317_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6396);
    acc = helper_317_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6397);
    acc = helper_317_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6398);
    acc = helper_317_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6399);
    acc = helper_317_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6400);
    acc = helper_317_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6401);
    acc = helper_317_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6402);
    acc = helper_317_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6403);
    acc = helper_317_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6404);
    acc = helper_317_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6405);
    acc = helper_317_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6406);
    acc = helper_317_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6407);
    acc = helper_317_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6408);
    acc = helper_317_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6409);
    acc = helper_317_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6410);
    acc = helper_317_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6411);
    acc = helper_317_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6412);
    acc = helper_317_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6413);
    acc = helper_317_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6414);
    acc = helper_317_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6415);
    acc = helper_317_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6416);
    acc = helper_317_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6417);
    acc = helper_317_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6418);
    acc = helper_317_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6419);
    acc = helper_317_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6420);
    acc = helper_317_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6421);
    acc = helper_317_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6422);
    acc = helper_317_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6423);
    acc = helper_317_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6424);
    acc
}

pub fn helper_317_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(317);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9827)
}

pub fn helper_317_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(318);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9828)
}

pub fn helper_317_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(319);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9829)
}

pub fn helper_317_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(320);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9830)
}

pub fn helper_317_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(321);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9831)
}

pub fn helper_317_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(322);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9832)
}

pub fn helper_317_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(323);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9833)
}

pub fn helper_317_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(324);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9834)
}

pub fn helper_317_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(325);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9835)
}

pub fn helper_317_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(326);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9836)
}

pub fn helper_317_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(327);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9837)
}

pub fn helper_317_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(328);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9838)
}

pub fn helper_317_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(329);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9839)
}

pub fn helper_317_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(330);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9840)
}

pub fn helper_317_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(331);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9841)
}

pub fn helper_317_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(332);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9842)
}

pub fn helper_317_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(333);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9843)
}

pub fn helper_317_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(334);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9844)
}

pub fn helper_317_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(335);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9845)
}

pub fn helper_317_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(336);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9846)
}

pub fn helper_317_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(337);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9847)
}

pub fn helper_317_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(338);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9848)
}

pub fn helper_317_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(339);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9849)
}

pub fn helper_317_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(340);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9850)
}

pub fn helper_317_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(341);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9851)
}

pub fn helper_317_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(342);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9852)
}

pub fn helper_317_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(343);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9853)
}

pub fn helper_317_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(344);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9854)
}

pub fn helper_317_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(345);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9855)
}

pub fn helper_317_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(346);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9856)
}

pub fn helper_317_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(347);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9857)
}

pub fn helper_317_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(348);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9858)
}

pub fn helper_317_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(349);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9859)
}

pub fn helper_317_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(350);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9860)
}

pub fn helper_317_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(351);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9861)
}

pub fn helper_317_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(352);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9862)
}
