pub fn mix_164(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(181);
    acc = helper_164_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3788);
    acc = helper_164_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3789);
    acc = helper_164_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3790);
    acc = helper_164_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3791);
    acc = helper_164_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3792);
    acc = helper_164_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3793);
    acc = helper_164_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3794);
    acc = helper_164_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3795);
    acc = helper_164_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3796);
    acc = helper_164_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3797);
    acc = helper_164_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3798);
    acc = helper_164_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3799);
    acc = helper_164_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3800);
    acc = helper_164_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3801);
    acc = helper_164_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3802);
    acc = helper_164_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3803);
    acc = helper_164_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3804);
    acc = helper_164_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3805);
    acc = helper_164_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3806);
    acc = helper_164_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3807);
    acc = helper_164_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3808);
    acc = helper_164_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3809);
    acc = helper_164_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3810);
    acc = helper_164_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3811);
    acc = helper_164_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3812);
    acc = helper_164_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3813);
    acc = helper_164_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3814);
    acc = helper_164_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3815);
    acc = helper_164_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3816);
    acc = helper_164_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3817);
    acc = helper_164_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3818);
    acc = helper_164_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3819);
    acc = helper_164_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3820);
    acc = helper_164_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3821);
    acc = helper_164_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3822);
    acc = helper_164_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3823);
    acc
}

pub fn helper_164_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(164);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5084)
}

pub fn helper_164_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(165);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5085)
}

pub fn helper_164_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(166);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5086)
}

pub fn helper_164_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(167);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5087)
}

pub fn helper_164_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(168);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5088)
}

pub fn helper_164_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(169);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5089)
}

pub fn helper_164_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(170);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5090)
}

pub fn helper_164_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(171);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5091)
}

pub fn helper_164_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(172);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5092)
}

pub fn helper_164_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(173);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5093)
}

pub fn helper_164_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(174);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5094)
}

pub fn helper_164_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(175);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5095)
}

pub fn helper_164_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(176);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5096)
}

pub fn helper_164_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(177);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5097)
}

pub fn helper_164_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(178);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5098)
}

pub fn helper_164_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(179);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5099)
}

pub fn helper_164_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(180);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5100)
}

pub fn helper_164_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(181);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5101)
}

pub fn helper_164_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(182);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5102)
}

pub fn helper_164_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(183);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5103)
}

pub fn helper_164_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(184);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5104)
}

pub fn helper_164_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(185);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5105)
}

pub fn helper_164_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(186);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5106)
}

pub fn helper_164_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(187);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5107)
}

pub fn helper_164_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(188);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5108)
}

pub fn helper_164_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(189);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5109)
}

pub fn helper_164_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(190);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5110)
}

pub fn helper_164_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(191);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5111)
}

pub fn helper_164_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(192);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5112)
}

pub fn helper_164_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(193);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5113)
}

pub fn helper_164_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(194);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5114)
}

pub fn helper_164_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(195);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5115)
}

pub fn helper_164_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(196);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5116)
}

pub fn helper_164_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(197);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5117)
}

pub fn helper_164_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(198);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5118)
}

pub fn helper_164_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(199);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5119)
}
