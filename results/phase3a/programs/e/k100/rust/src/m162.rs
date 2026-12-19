pub fn mix_162(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(179);
    acc = helper_162_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3754);
    acc = helper_162_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3755);
    acc = helper_162_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3756);
    acc = helper_162_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3757);
    acc = helper_162_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3758);
    acc = helper_162_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3759);
    acc = helper_162_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3760);
    acc = helper_162_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3761);
    acc = helper_162_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3762);
    acc = helper_162_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3763);
    acc = helper_162_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3764);
    acc = helper_162_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3765);
    acc = helper_162_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3766);
    acc = helper_162_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3767);
    acc = helper_162_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3768);
    acc = helper_162_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3769);
    acc = helper_162_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3770);
    acc = helper_162_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3771);
    acc = helper_162_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3772);
    acc = helper_162_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3773);
    acc = helper_162_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3774);
    acc = helper_162_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3775);
    acc = helper_162_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3776);
    acc = helper_162_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3777);
    acc = helper_162_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3778);
    acc = helper_162_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3779);
    acc = helper_162_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3780);
    acc = helper_162_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3781);
    acc = helper_162_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3782);
    acc = helper_162_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3783);
    acc = helper_162_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3784);
    acc = helper_162_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3785);
    acc = helper_162_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3786);
    acc = helper_162_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3787);
    acc = helper_162_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3788);
    acc = helper_162_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3789);
    acc
}

pub fn helper_162_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(162);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5022)
}

pub fn helper_162_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(163);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5023)
}

pub fn helper_162_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(164);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5024)
}

pub fn helper_162_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(165);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5025)
}

pub fn helper_162_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(166);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5026)
}

pub fn helper_162_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(167);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5027)
}

pub fn helper_162_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(168);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5028)
}

pub fn helper_162_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(169);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5029)
}

pub fn helper_162_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(170);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5030)
}

pub fn helper_162_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(171);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5031)
}

pub fn helper_162_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(172);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5032)
}

pub fn helper_162_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(173);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5033)
}

pub fn helper_162_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(174);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5034)
}

pub fn helper_162_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(175);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5035)
}

pub fn helper_162_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(176);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5036)
}

pub fn helper_162_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(177);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5037)
}

pub fn helper_162_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(178);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5038)
}

pub fn helper_162_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(179);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5039)
}

pub fn helper_162_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(180);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5040)
}

pub fn helper_162_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(181);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5041)
}

pub fn helper_162_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(182);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5042)
}

pub fn helper_162_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(183);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5043)
}

pub fn helper_162_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(184);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5044)
}

pub fn helper_162_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(185);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5045)
}

pub fn helper_162_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(186);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5046)
}

pub fn helper_162_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(187);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5047)
}

pub fn helper_162_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(188);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5048)
}

pub fn helper_162_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(189);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5049)
}

pub fn helper_162_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(190);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5050)
}

pub fn helper_162_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(191);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5051)
}

pub fn helper_162_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(192);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5052)
}

pub fn helper_162_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(193);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5053)
}

pub fn helper_162_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(194);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5054)
}

pub fn helper_162_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(195);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5055)
}

pub fn helper_162_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(196);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5056)
}

pub fn helper_162_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(197);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5057)
}
