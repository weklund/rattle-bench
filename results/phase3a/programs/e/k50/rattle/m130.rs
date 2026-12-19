pub fn mix_130(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(147);
    acc = helper_130_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3210);
    acc = helper_130_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3211);
    acc = helper_130_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3212);
    acc = helper_130_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3213);
    acc = helper_130_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3214);
    acc = helper_130_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3215);
    acc = helper_130_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3216);
    acc = helper_130_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3217);
    acc = helper_130_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3218);
    acc = helper_130_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3219);
    acc = helper_130_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3220);
    acc = helper_130_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3221);
    acc = helper_130_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3222);
    acc = helper_130_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3223);
    acc = helper_130_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3224);
    acc = helper_130_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3225);
    acc = helper_130_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3226);
    acc = helper_130_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3227);
    acc = helper_130_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3228);
    acc = helper_130_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3229);
    acc = helper_130_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3230);
    acc = helper_130_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3231);
    acc = helper_130_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3232);
    acc = helper_130_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3233);
    acc = helper_130_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3234);
    acc = helper_130_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3235);
    acc = helper_130_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3236);
    acc = helper_130_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3237);
    acc = helper_130_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3238);
    acc = helper_130_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3239);
    acc = helper_130_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3240);
    acc = helper_130_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3241);
    acc = helper_130_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3242);
    acc = helper_130_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3243);
    acc = helper_130_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3244);
    acc = helper_130_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3245);
    acc
}

pub fn helper_130_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(130);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4030)
}

pub fn helper_130_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(131);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4031)
}

pub fn helper_130_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(132);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4032)
}

pub fn helper_130_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(133);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4033)
}

pub fn helper_130_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(134);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4034)
}

pub fn helper_130_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(135);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4035)
}

pub fn helper_130_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(136);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4036)
}

pub fn helper_130_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(137);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4037)
}

pub fn helper_130_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(138);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4038)
}

pub fn helper_130_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(139);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4039)
}

pub fn helper_130_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(140);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4040)
}

pub fn helper_130_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(141);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4041)
}

pub fn helper_130_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(142);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4042)
}

pub fn helper_130_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(143);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4043)
}

pub fn helper_130_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(144);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4044)
}

pub fn helper_130_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(145);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4045)
}

pub fn helper_130_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(146);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4046)
}

pub fn helper_130_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(147);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4047)
}

pub fn helper_130_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(148);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4048)
}

pub fn helper_130_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(149);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4049)
}

pub fn helper_130_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(150);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4050)
}

pub fn helper_130_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(151);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4051)
}

pub fn helper_130_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(152);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4052)
}

pub fn helper_130_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(153);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4053)
}

pub fn helper_130_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(154);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4054)
}

pub fn helper_130_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(155);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4055)
}

pub fn helper_130_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(156);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4056)
}

pub fn helper_130_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(157);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4057)
}

pub fn helper_130_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(158);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4058)
}

pub fn helper_130_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(159);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4059)
}

pub fn helper_130_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(160);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4060)
}

pub fn helper_130_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(161);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4061)
}

pub fn helper_130_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(162);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4062)
}

pub fn helper_130_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(163);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4063)
}

pub fn helper_130_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(164);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4064)
}

pub fn helper_130_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(165);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4065)
}
