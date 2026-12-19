pub fn mix_163(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(180);
    acc = helper_163_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3771);
    acc = helper_163_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3772);
    acc = helper_163_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3773);
    acc = helper_163_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3774);
    acc = helper_163_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3775);
    acc = helper_163_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3776);
    acc = helper_163_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3777);
    acc = helper_163_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3778);
    acc = helper_163_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3779);
    acc = helper_163_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3780);
    acc = helper_163_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3781);
    acc = helper_163_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3782);
    acc = helper_163_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3783);
    acc = helper_163_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3784);
    acc = helper_163_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3785);
    acc = helper_163_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3786);
    acc = helper_163_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3787);
    acc = helper_163_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3788);
    acc = helper_163_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3789);
    acc = helper_163_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3790);
    acc = helper_163_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3791);
    acc = helper_163_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3792);
    acc = helper_163_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3793);
    acc = helper_163_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3794);
    acc = helper_163_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3795);
    acc = helper_163_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3796);
    acc = helper_163_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3797);
    acc = helper_163_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3798);
    acc = helper_163_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3799);
    acc = helper_163_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3800);
    acc = helper_163_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3801);
    acc = helper_163_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3802);
    acc = helper_163_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3803);
    acc = helper_163_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3804);
    acc = helper_163_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3805);
    acc = helper_163_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3806);
    acc
}

pub fn helper_163_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(163);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5053)
}

pub fn helper_163_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(164);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5054)
}

pub fn helper_163_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(165);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5055)
}

pub fn helper_163_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(166);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5056)
}

pub fn helper_163_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(167);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5057)
}

pub fn helper_163_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(168);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5058)
}

pub fn helper_163_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(169);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5059)
}

pub fn helper_163_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(170);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5060)
}

pub fn helper_163_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(171);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5061)
}

pub fn helper_163_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(172);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5062)
}

pub fn helper_163_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(173);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5063)
}

pub fn helper_163_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(174);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5064)
}

pub fn helper_163_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(175);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5065)
}

pub fn helper_163_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(176);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5066)
}

pub fn helper_163_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(177);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5067)
}

pub fn helper_163_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(178);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5068)
}

pub fn helper_163_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(179);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5069)
}

pub fn helper_163_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(180);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5070)
}

pub fn helper_163_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(181);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5071)
}

pub fn helper_163_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(182);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5072)
}

pub fn helper_163_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(183);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5073)
}

pub fn helper_163_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(184);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5074)
}

pub fn helper_163_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(185);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5075)
}

pub fn helper_163_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(186);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5076)
}

pub fn helper_163_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(187);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5077)
}

pub fn helper_163_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(188);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5078)
}

pub fn helper_163_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(189);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5079)
}

pub fn helper_163_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(190);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5080)
}

pub fn helper_163_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(191);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5081)
}

pub fn helper_163_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(192);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5082)
}

pub fn helper_163_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(193);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5083)
}

pub fn helper_163_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(194);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5084)
}

pub fn helper_163_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(195);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5085)
}

pub fn helper_163_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(196);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5086)
}

pub fn helper_163_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(197);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5087)
}

pub fn helper_163_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(198);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5088)
}
