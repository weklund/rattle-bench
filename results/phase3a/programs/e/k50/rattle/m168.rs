pub fn mix_168(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(185);
    acc = helper_168_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3856);
    acc = helper_168_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3857);
    acc = helper_168_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3858);
    acc = helper_168_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3859);
    acc = helper_168_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3860);
    acc = helper_168_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3861);
    acc = helper_168_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3862);
    acc = helper_168_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3863);
    acc = helper_168_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3864);
    acc = helper_168_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3865);
    acc = helper_168_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3866);
    acc = helper_168_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3867);
    acc = helper_168_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3868);
    acc = helper_168_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3869);
    acc = helper_168_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3870);
    acc = helper_168_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3871);
    acc = helper_168_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3872);
    acc = helper_168_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3873);
    acc = helper_168_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3874);
    acc = helper_168_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3875);
    acc = helper_168_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3876);
    acc = helper_168_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3877);
    acc = helper_168_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3878);
    acc = helper_168_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3879);
    acc = helper_168_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3880);
    acc = helper_168_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3881);
    acc = helper_168_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3882);
    acc = helper_168_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3883);
    acc = helper_168_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3884);
    acc = helper_168_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3885);
    acc = helper_168_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3886);
    acc = helper_168_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3887);
    acc = helper_168_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3888);
    acc = helper_168_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3889);
    acc = helper_168_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3890);
    acc = helper_168_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3891);
    acc
}

pub fn helper_168_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(168);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5208)
}

pub fn helper_168_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(169);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5209)
}

pub fn helper_168_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(170);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5210)
}

pub fn helper_168_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(171);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5211)
}

pub fn helper_168_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(172);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5212)
}

pub fn helper_168_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(173);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5213)
}

pub fn helper_168_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(174);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5214)
}

pub fn helper_168_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(175);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5215)
}

pub fn helper_168_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(176);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5216)
}

pub fn helper_168_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(177);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5217)
}

pub fn helper_168_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(178);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5218)
}

pub fn helper_168_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(179);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5219)
}

pub fn helper_168_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(180);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5220)
}

pub fn helper_168_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(181);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5221)
}

pub fn helper_168_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(182);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5222)
}

pub fn helper_168_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(183);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5223)
}

pub fn helper_168_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(184);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5224)
}

pub fn helper_168_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(185);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5225)
}

pub fn helper_168_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(186);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5226)
}

pub fn helper_168_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(187);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5227)
}

pub fn helper_168_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(188);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5228)
}

pub fn helper_168_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(189);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5229)
}

pub fn helper_168_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(190);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5230)
}

pub fn helper_168_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(191);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5231)
}

pub fn helper_168_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(192);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5232)
}

pub fn helper_168_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(193);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5233)
}

pub fn helper_168_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(194);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5234)
}

pub fn helper_168_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(195);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5235)
}

pub fn helper_168_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(196);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5236)
}

pub fn helper_168_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(197);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5237)
}

pub fn helper_168_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(198);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5238)
}

pub fn helper_168_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(199);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5239)
}

pub fn helper_168_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(200);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5240)
}

pub fn helper_168_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(201);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5241)
}

pub fn helper_168_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(202);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5242)
}

pub fn helper_168_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(203);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5243)
}
