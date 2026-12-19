pub fn mix_211(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(228);
    acc = helper_211_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4587);
    acc = helper_211_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4588);
    acc = helper_211_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4589);
    acc = helper_211_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4590);
    acc = helper_211_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4591);
    acc = helper_211_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4592);
    acc = helper_211_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4593);
    acc = helper_211_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4594);
    acc = helper_211_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4595);
    acc = helper_211_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4596);
    acc = helper_211_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4597);
    acc = helper_211_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4598);
    acc = helper_211_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4599);
    acc = helper_211_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4600);
    acc = helper_211_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4601);
    acc = helper_211_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4602);
    acc = helper_211_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4603);
    acc = helper_211_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4604);
    acc = helper_211_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4605);
    acc = helper_211_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4606);
    acc = helper_211_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4607);
    acc = helper_211_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4608);
    acc = helper_211_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4609);
    acc = helper_211_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4610);
    acc = helper_211_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4611);
    acc = helper_211_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4612);
    acc = helper_211_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4613);
    acc = helper_211_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4614);
    acc = helper_211_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4615);
    acc = helper_211_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4616);
    acc = helper_211_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4617);
    acc = helper_211_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4618);
    acc = helper_211_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4619);
    acc = helper_211_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4620);
    acc = helper_211_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4621);
    acc = helper_211_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4622);
    acc
}

pub fn helper_211_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(211);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6541)
}

pub fn helper_211_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(212);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6542)
}

pub fn helper_211_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(213);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6543)
}

pub fn helper_211_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(214);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6544)
}

pub fn helper_211_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(215);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6545)
}

pub fn helper_211_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(216);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6546)
}

pub fn helper_211_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(217);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6547)
}

pub fn helper_211_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(218);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6548)
}

pub fn helper_211_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(219);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6549)
}

pub fn helper_211_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(220);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6550)
}

pub fn helper_211_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(221);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6551)
}

pub fn helper_211_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(222);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6552)
}

pub fn helper_211_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(223);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6553)
}

pub fn helper_211_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(224);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6554)
}

pub fn helper_211_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(225);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6555)
}

pub fn helper_211_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(226);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6556)
}

pub fn helper_211_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(227);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6557)
}

pub fn helper_211_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(228);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6558)
}

pub fn helper_211_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(229);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6559)
}

pub fn helper_211_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(230);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6560)
}

pub fn helper_211_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(231);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6561)
}

pub fn helper_211_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(232);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6562)
}

pub fn helper_211_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(233);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6563)
}

pub fn helper_211_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(234);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6564)
}

pub fn helper_211_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(235);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6565)
}

pub fn helper_211_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(236);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6566)
}

pub fn helper_211_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(237);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6567)
}

pub fn helper_211_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(238);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6568)
}

pub fn helper_211_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(239);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6569)
}

pub fn helper_211_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(240);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6570)
}

pub fn helper_211_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(241);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6571)
}

pub fn helper_211_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(242);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6572)
}

pub fn helper_211_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(243);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6573)
}

pub fn helper_211_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(244);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6574)
}

pub fn helper_211_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(245);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6575)
}

pub fn helper_211_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(246);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6576)
}
