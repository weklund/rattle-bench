pub fn mix_161(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(178);
    acc = helper_161_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3737);
    acc = helper_161_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3738);
    acc = helper_161_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3739);
    acc = helper_161_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3740);
    acc = helper_161_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3741);
    acc = helper_161_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3742);
    acc = helper_161_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3743);
    acc = helper_161_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3744);
    acc = helper_161_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3745);
    acc = helper_161_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3746);
    acc = helper_161_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3747);
    acc = helper_161_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3748);
    acc = helper_161_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3749);
    acc = helper_161_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3750);
    acc = helper_161_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3751);
    acc = helper_161_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3752);
    acc = helper_161_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3753);
    acc = helper_161_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3754);
    acc = helper_161_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3755);
    acc = helper_161_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3756);
    acc = helper_161_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3757);
    acc = helper_161_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3758);
    acc = helper_161_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3759);
    acc = helper_161_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3760);
    acc = helper_161_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3761);
    acc = helper_161_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3762);
    acc = helper_161_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3763);
    acc = helper_161_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3764);
    acc = helper_161_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3765);
    acc = helper_161_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3766);
    acc = helper_161_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3767);
    acc = helper_161_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3768);
    acc = helper_161_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3769);
    acc = helper_161_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3770);
    acc = helper_161_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3771);
    acc = helper_161_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3772);
    acc
}

pub fn helper_161_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(161);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4991)
}

pub fn helper_161_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(162);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4992)
}

pub fn helper_161_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(163);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4993)
}

pub fn helper_161_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(164);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4994)
}

pub fn helper_161_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(165);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4995)
}

pub fn helper_161_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(166);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4996)
}

pub fn helper_161_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(167);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4997)
}

pub fn helper_161_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(168);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4998)
}

pub fn helper_161_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(169);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4999)
}

pub fn helper_161_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(170);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5000)
}

pub fn helper_161_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(171);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5001)
}

pub fn helper_161_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(172);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5002)
}

pub fn helper_161_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(173);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5003)
}

pub fn helper_161_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(174);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5004)
}

pub fn helper_161_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(175);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5005)
}

pub fn helper_161_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(176);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5006)
}

pub fn helper_161_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(177);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5007)
}

pub fn helper_161_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(178);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5008)
}

pub fn helper_161_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(179);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5009)
}

pub fn helper_161_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(180);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5010)
}

pub fn helper_161_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(181);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5011)
}

pub fn helper_161_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(182);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5012)
}

pub fn helper_161_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(183);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5013)
}

pub fn helper_161_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(184);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5014)
}

pub fn helper_161_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(185);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5015)
}

pub fn helper_161_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(186);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5016)
}

pub fn helper_161_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(187);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5017)
}

pub fn helper_161_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(188);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5018)
}

pub fn helper_161_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(189);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5019)
}

pub fn helper_161_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(190);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5020)
}

pub fn helper_161_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(191);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5021)
}

pub fn helper_161_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(192);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5022)
}

pub fn helper_161_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(193);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5023)
}

pub fn helper_161_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(194);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5024)
}

pub fn helper_161_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(195);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5025)
}

pub fn helper_161_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(196);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5026)
}
