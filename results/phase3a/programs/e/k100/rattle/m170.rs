pub fn mix_170(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(187);
    acc = helper_170_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3890);
    acc = helper_170_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3891);
    acc = helper_170_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3892);
    acc = helper_170_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3893);
    acc = helper_170_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3894);
    acc = helper_170_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3895);
    acc = helper_170_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3896);
    acc = helper_170_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3897);
    acc = helper_170_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3898);
    acc = helper_170_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3899);
    acc = helper_170_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3900);
    acc = helper_170_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3901);
    acc = helper_170_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3902);
    acc = helper_170_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3903);
    acc = helper_170_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3904);
    acc = helper_170_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3905);
    acc = helper_170_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3906);
    acc = helper_170_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3907);
    acc = helper_170_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3908);
    acc = helper_170_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3909);
    acc = helper_170_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3910);
    acc = helper_170_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3911);
    acc = helper_170_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3912);
    acc = helper_170_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3913);
    acc = helper_170_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3914);
    acc = helper_170_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3915);
    acc = helper_170_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3916);
    acc = helper_170_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3917);
    acc = helper_170_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3918);
    acc = helper_170_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3919);
    acc = helper_170_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3920);
    acc = helper_170_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3921);
    acc = helper_170_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3922);
    acc = helper_170_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3923);
    acc = helper_170_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3924);
    acc = helper_170_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3925);
    acc
}

pub fn helper_170_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(170);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5270)
}

pub fn helper_170_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(171);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5271)
}

pub fn helper_170_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(172);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5272)
}

pub fn helper_170_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(173);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5273)
}

pub fn helper_170_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(174);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5274)
}

pub fn helper_170_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(175);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5275)
}

pub fn helper_170_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(176);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5276)
}

pub fn helper_170_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(177);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5277)
}

pub fn helper_170_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(178);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5278)
}

pub fn helper_170_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(179);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5279)
}

pub fn helper_170_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(180);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5280)
}

pub fn helper_170_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(181);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5281)
}

pub fn helper_170_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(182);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5282)
}

pub fn helper_170_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(183);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5283)
}

pub fn helper_170_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(184);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5284)
}

pub fn helper_170_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(185);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5285)
}

pub fn helper_170_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(186);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5286)
}

pub fn helper_170_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(187);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5287)
}

pub fn helper_170_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(188);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5288)
}

pub fn helper_170_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(189);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5289)
}

pub fn helper_170_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(190);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5290)
}

pub fn helper_170_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(191);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5291)
}

pub fn helper_170_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(192);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5292)
}

pub fn helper_170_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(193);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5293)
}

pub fn helper_170_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(194);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5294)
}

pub fn helper_170_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(195);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5295)
}

pub fn helper_170_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(196);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5296)
}

pub fn helper_170_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(197);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5297)
}

pub fn helper_170_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(198);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5298)
}

pub fn helper_170_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(199);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5299)
}

pub fn helper_170_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(200);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5300)
}

pub fn helper_170_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(201);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5301)
}

pub fn helper_170_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(202);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5302)
}

pub fn helper_170_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(203);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5303)
}

pub fn helper_170_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(204);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5304)
}

pub fn helper_170_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(205);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5305)
}
