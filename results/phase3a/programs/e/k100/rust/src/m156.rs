pub fn mix_156(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(173);
    acc = helper_156_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3652);
    acc = helper_156_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3653);
    acc = helper_156_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3654);
    acc = helper_156_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3655);
    acc = helper_156_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3656);
    acc = helper_156_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3657);
    acc = helper_156_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3658);
    acc = helper_156_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3659);
    acc = helper_156_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3660);
    acc = helper_156_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3661);
    acc = helper_156_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3662);
    acc = helper_156_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3663);
    acc = helper_156_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3664);
    acc = helper_156_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3665);
    acc = helper_156_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3666);
    acc = helper_156_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3667);
    acc = helper_156_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3668);
    acc = helper_156_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3669);
    acc = helper_156_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3670);
    acc = helper_156_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3671);
    acc = helper_156_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3672);
    acc = helper_156_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3673);
    acc = helper_156_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3674);
    acc = helper_156_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3675);
    acc = helper_156_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3676);
    acc = helper_156_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3677);
    acc = helper_156_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3678);
    acc = helper_156_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3679);
    acc = helper_156_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3680);
    acc = helper_156_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3681);
    acc = helper_156_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3682);
    acc = helper_156_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3683);
    acc = helper_156_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3684);
    acc = helper_156_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3685);
    acc = helper_156_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3686);
    acc = helper_156_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3687);
    acc
}

pub fn helper_156_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(156);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4836)
}

pub fn helper_156_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(157);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4837)
}

pub fn helper_156_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(158);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4838)
}

pub fn helper_156_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(159);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4839)
}

pub fn helper_156_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(160);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4840)
}

pub fn helper_156_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(161);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4841)
}

pub fn helper_156_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(162);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4842)
}

pub fn helper_156_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(163);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4843)
}

pub fn helper_156_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(164);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4844)
}

pub fn helper_156_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(165);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4845)
}

pub fn helper_156_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(166);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4846)
}

pub fn helper_156_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(167);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4847)
}

pub fn helper_156_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(168);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4848)
}

pub fn helper_156_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(169);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4849)
}

pub fn helper_156_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(170);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4850)
}

pub fn helper_156_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(171);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4851)
}

pub fn helper_156_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(172);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4852)
}

pub fn helper_156_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(173);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4853)
}

pub fn helper_156_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(174);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4854)
}

pub fn helper_156_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(175);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4855)
}

pub fn helper_156_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(176);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4856)
}

pub fn helper_156_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(177);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4857)
}

pub fn helper_156_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(178);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4858)
}

pub fn helper_156_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(179);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4859)
}

pub fn helper_156_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(180);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4860)
}

pub fn helper_156_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(181);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4861)
}

pub fn helper_156_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(182);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4862)
}

pub fn helper_156_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(183);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4863)
}

pub fn helper_156_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(184);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4864)
}

pub fn helper_156_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(185);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4865)
}

pub fn helper_156_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(186);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4866)
}

pub fn helper_156_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(187);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4867)
}

pub fn helper_156_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(188);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4868)
}

pub fn helper_156_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(189);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4869)
}

pub fn helper_156_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(190);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4870)
}

pub fn helper_156_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(191);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4871)
}
