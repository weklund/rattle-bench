pub fn mix_169(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(186);
    acc = helper_169_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3873);
    acc = helper_169_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3874);
    acc = helper_169_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3875);
    acc = helper_169_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3876);
    acc = helper_169_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3877);
    acc = helper_169_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3878);
    acc = helper_169_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3879);
    acc = helper_169_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3880);
    acc = helper_169_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3881);
    acc = helper_169_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3882);
    acc = helper_169_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3883);
    acc = helper_169_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3884);
    acc = helper_169_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3885);
    acc = helper_169_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3886);
    acc = helper_169_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3887);
    acc = helper_169_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3888);
    acc = helper_169_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3889);
    acc = helper_169_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3890);
    acc = helper_169_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3891);
    acc = helper_169_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3892);
    acc = helper_169_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3893);
    acc = helper_169_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3894);
    acc = helper_169_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3895);
    acc = helper_169_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3896);
    acc = helper_169_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3897);
    acc = helper_169_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3898);
    acc = helper_169_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3899);
    acc = helper_169_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3900);
    acc = helper_169_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3901);
    acc = helper_169_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3902);
    acc = helper_169_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3903);
    acc = helper_169_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3904);
    acc = helper_169_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3905);
    acc = helper_169_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3906);
    acc = helper_169_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3907);
    acc = helper_169_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3908);
    acc
}

pub fn helper_169_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(169);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5239)
}

pub fn helper_169_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(170);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5240)
}

pub fn helper_169_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(171);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5241)
}

pub fn helper_169_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(172);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5242)
}

pub fn helper_169_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(173);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5243)
}

pub fn helper_169_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(174);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5244)
}

pub fn helper_169_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(175);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5245)
}

pub fn helper_169_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(176);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5246)
}

pub fn helper_169_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(177);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5247)
}

pub fn helper_169_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(178);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5248)
}

pub fn helper_169_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(179);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5249)
}

pub fn helper_169_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(180);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5250)
}

pub fn helper_169_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(181);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5251)
}

pub fn helper_169_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(182);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5252)
}

pub fn helper_169_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(183);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5253)
}

pub fn helper_169_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(184);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5254)
}

pub fn helper_169_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(185);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5255)
}

pub fn helper_169_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(186);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5256)
}

pub fn helper_169_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(187);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5257)
}

pub fn helper_169_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(188);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5258)
}

pub fn helper_169_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(189);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5259)
}

pub fn helper_169_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(190);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5260)
}

pub fn helper_169_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(191);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5261)
}

pub fn helper_169_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(192);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5262)
}

pub fn helper_169_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(193);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5263)
}

pub fn helper_169_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(194);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5264)
}

pub fn helper_169_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(195);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5265)
}

pub fn helper_169_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(196);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5266)
}

pub fn helper_169_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(197);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5267)
}

pub fn helper_169_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(198);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5268)
}

pub fn helper_169_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(199);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5269)
}

pub fn helper_169_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(200);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5270)
}

pub fn helper_169_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(201);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5271)
}

pub fn helper_169_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(202);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5272)
}

pub fn helper_169_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(203);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5273)
}

pub fn helper_169_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(204);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5274)
}
