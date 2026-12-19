pub fn mix_165(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(182);
    acc = helper_165_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3805);
    acc = helper_165_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3806);
    acc = helper_165_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3807);
    acc = helper_165_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3808);
    acc = helper_165_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3809);
    acc = helper_165_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3810);
    acc = helper_165_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3811);
    acc = helper_165_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3812);
    acc = helper_165_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3813);
    acc = helper_165_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3814);
    acc = helper_165_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3815);
    acc = helper_165_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3816);
    acc = helper_165_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3817);
    acc = helper_165_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3818);
    acc = helper_165_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3819);
    acc = helper_165_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3820);
    acc = helper_165_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3821);
    acc = helper_165_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3822);
    acc = helper_165_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3823);
    acc = helper_165_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3824);
    acc = helper_165_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3825);
    acc = helper_165_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3826);
    acc = helper_165_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3827);
    acc = helper_165_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3828);
    acc = helper_165_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3829);
    acc = helper_165_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3830);
    acc = helper_165_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3831);
    acc = helper_165_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3832);
    acc = helper_165_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3833);
    acc = helper_165_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3834);
    acc = helper_165_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3835);
    acc = helper_165_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3836);
    acc = helper_165_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3837);
    acc = helper_165_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3838);
    acc = helper_165_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3839);
    acc = helper_165_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3840);
    acc
}

pub fn helper_165_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(165);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5115)
}

pub fn helper_165_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(166);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5116)
}

pub fn helper_165_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(167);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5117)
}

pub fn helper_165_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(168);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5118)
}

pub fn helper_165_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(169);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5119)
}

pub fn helper_165_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(170);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5120)
}

pub fn helper_165_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(171);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5121)
}

pub fn helper_165_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(172);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5122)
}

pub fn helper_165_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(173);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5123)
}

pub fn helper_165_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(174);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5124)
}

pub fn helper_165_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(175);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5125)
}

pub fn helper_165_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(176);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5126)
}

pub fn helper_165_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(177);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5127)
}

pub fn helper_165_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(178);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5128)
}

pub fn helper_165_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(179);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5129)
}

pub fn helper_165_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(180);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5130)
}

pub fn helper_165_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(181);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5131)
}

pub fn helper_165_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(182);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5132)
}

pub fn helper_165_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(183);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5133)
}

pub fn helper_165_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(184);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5134)
}

pub fn helper_165_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(185);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5135)
}

pub fn helper_165_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(186);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5136)
}

pub fn helper_165_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(187);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5137)
}

pub fn helper_165_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(188);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5138)
}

pub fn helper_165_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(189);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5139)
}

pub fn helper_165_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(190);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5140)
}

pub fn helper_165_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(191);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5141)
}

pub fn helper_165_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(192);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5142)
}

pub fn helper_165_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(193);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5143)
}

pub fn helper_165_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(194);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5144)
}

pub fn helper_165_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(195);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5145)
}

pub fn helper_165_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(196);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5146)
}

pub fn helper_165_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(197);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5147)
}

pub fn helper_165_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(198);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5148)
}

pub fn helper_165_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(199);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5149)
}

pub fn helper_165_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(200);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5150)
}
