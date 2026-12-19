pub fn mix_166(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(183);
    acc = helper_166_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3822);
    acc = helper_166_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3823);
    acc = helper_166_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3824);
    acc = helper_166_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3825);
    acc = helper_166_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3826);
    acc = helper_166_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3827);
    acc = helper_166_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3828);
    acc = helper_166_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3829);
    acc = helper_166_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3830);
    acc = helper_166_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3831);
    acc = helper_166_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3832);
    acc = helper_166_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3833);
    acc = helper_166_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3834);
    acc = helper_166_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3835);
    acc = helper_166_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3836);
    acc = helper_166_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3837);
    acc = helper_166_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3838);
    acc = helper_166_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3839);
    acc = helper_166_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3840);
    acc = helper_166_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3841);
    acc = helper_166_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3842);
    acc = helper_166_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3843);
    acc = helper_166_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3844);
    acc = helper_166_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3845);
    acc = helper_166_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3846);
    acc = helper_166_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3847);
    acc = helper_166_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3848);
    acc = helper_166_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3849);
    acc = helper_166_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3850);
    acc = helper_166_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3851);
    acc = helper_166_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3852);
    acc = helper_166_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3853);
    acc = helper_166_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3854);
    acc = helper_166_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3855);
    acc = helper_166_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3856);
    acc = helper_166_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3857);
    acc
}

pub fn helper_166_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(166);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5146)
}

pub fn helper_166_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(167);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5147)
}

pub fn helper_166_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(168);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5148)
}

pub fn helper_166_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(169);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5149)
}

pub fn helper_166_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(170);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5150)
}

pub fn helper_166_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(171);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5151)
}

pub fn helper_166_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(172);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5152)
}

pub fn helper_166_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(173);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5153)
}

pub fn helper_166_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(174);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5154)
}

pub fn helper_166_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(175);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5155)
}

pub fn helper_166_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(176);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5156)
}

pub fn helper_166_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(177);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5157)
}

pub fn helper_166_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(178);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5158)
}

pub fn helper_166_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(179);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5159)
}

pub fn helper_166_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(180);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5160)
}

pub fn helper_166_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(181);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5161)
}

pub fn helper_166_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(182);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5162)
}

pub fn helper_166_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(183);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5163)
}

pub fn helper_166_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(184);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5164)
}

pub fn helper_166_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(185);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5165)
}

pub fn helper_166_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(186);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5166)
}

pub fn helper_166_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(187);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5167)
}

pub fn helper_166_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(188);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5168)
}

pub fn helper_166_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(189);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5169)
}

pub fn helper_166_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(190);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5170)
}

pub fn helper_166_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(191);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5171)
}

pub fn helper_166_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(192);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5172)
}

pub fn helper_166_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(193);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5173)
}

pub fn helper_166_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(194);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5174)
}

pub fn helper_166_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(195);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5175)
}

pub fn helper_166_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(196);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5176)
}

pub fn helper_166_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(197);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5177)
}

pub fn helper_166_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(198);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5178)
}

pub fn helper_166_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(199);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5179)
}

pub fn helper_166_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(200);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5180)
}

pub fn helper_166_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(201);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5181)
}
