pub fn mix_155(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(172);
    acc = helper_155_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3635);
    acc = helper_155_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3636);
    acc = helper_155_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3637);
    acc = helper_155_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3638);
    acc = helper_155_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3639);
    acc = helper_155_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3640);
    acc = helper_155_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3641);
    acc = helper_155_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3642);
    acc = helper_155_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3643);
    acc = helper_155_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3644);
    acc = helper_155_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3645);
    acc = helper_155_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3646);
    acc = helper_155_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3647);
    acc = helper_155_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3648);
    acc = helper_155_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3649);
    acc = helper_155_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3650);
    acc = helper_155_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3651);
    acc = helper_155_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3652);
    acc = helper_155_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3653);
    acc = helper_155_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3654);
    acc = helper_155_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3655);
    acc = helper_155_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3656);
    acc = helper_155_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3657);
    acc = helper_155_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3658);
    acc = helper_155_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3659);
    acc = helper_155_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3660);
    acc = helper_155_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3661);
    acc = helper_155_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3662);
    acc = helper_155_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3663);
    acc = helper_155_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3664);
    acc = helper_155_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3665);
    acc = helper_155_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3666);
    acc = helper_155_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3667);
    acc = helper_155_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3668);
    acc = helper_155_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3669);
    acc = helper_155_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3670);
    acc
}

pub fn helper_155_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(155);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4805)
}

pub fn helper_155_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(156);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4806)
}

pub fn helper_155_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(157);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4807)
}

pub fn helper_155_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(158);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4808)
}

pub fn helper_155_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(159);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4809)
}

pub fn helper_155_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(160);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4810)
}

pub fn helper_155_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(161);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4811)
}

pub fn helper_155_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(162);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4812)
}

pub fn helper_155_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(163);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4813)
}

pub fn helper_155_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(164);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4814)
}

pub fn helper_155_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(165);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4815)
}

pub fn helper_155_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(166);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4816)
}

pub fn helper_155_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(167);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4817)
}

pub fn helper_155_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(168);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4818)
}

pub fn helper_155_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(169);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4819)
}

pub fn helper_155_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(170);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4820)
}

pub fn helper_155_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(171);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4821)
}

pub fn helper_155_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(172);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4822)
}

pub fn helper_155_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(173);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4823)
}

pub fn helper_155_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(174);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4824)
}

pub fn helper_155_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(175);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4825)
}

pub fn helper_155_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(176);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4826)
}

pub fn helper_155_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(177);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4827)
}

pub fn helper_155_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(178);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4828)
}

pub fn helper_155_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(179);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4829)
}

pub fn helper_155_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(180);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4830)
}

pub fn helper_155_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(181);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4831)
}

pub fn helper_155_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(182);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4832)
}

pub fn helper_155_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(183);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4833)
}

pub fn helper_155_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(184);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4834)
}

pub fn helper_155_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(185);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4835)
}

pub fn helper_155_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(186);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4836)
}

pub fn helper_155_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(187);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4837)
}

pub fn helper_155_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(188);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4838)
}

pub fn helper_155_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(189);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4839)
}

pub fn helper_155_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(190);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4840)
}
