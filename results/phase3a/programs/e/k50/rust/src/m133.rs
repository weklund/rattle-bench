pub fn mix_133(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(150);
    acc = helper_133_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3261);
    acc = helper_133_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3262);
    acc = helper_133_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3263);
    acc = helper_133_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3264);
    acc = helper_133_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3265);
    acc = helper_133_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3266);
    acc = helper_133_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3267);
    acc = helper_133_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3268);
    acc = helper_133_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3269);
    acc = helper_133_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3270);
    acc = helper_133_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3271);
    acc = helper_133_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3272);
    acc = helper_133_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3273);
    acc = helper_133_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3274);
    acc = helper_133_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3275);
    acc = helper_133_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3276);
    acc = helper_133_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3277);
    acc = helper_133_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3278);
    acc = helper_133_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3279);
    acc = helper_133_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3280);
    acc = helper_133_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3281);
    acc = helper_133_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3282);
    acc = helper_133_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3283);
    acc = helper_133_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3284);
    acc = helper_133_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3285);
    acc = helper_133_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3286);
    acc = helper_133_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3287);
    acc = helper_133_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3288);
    acc = helper_133_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3289);
    acc = helper_133_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3290);
    acc = helper_133_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3291);
    acc = helper_133_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3292);
    acc = helper_133_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3293);
    acc = helper_133_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3294);
    acc = helper_133_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3295);
    acc = helper_133_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3296);
    acc
}

pub fn helper_133_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(133);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4123)
}

pub fn helper_133_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(134);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4124)
}

pub fn helper_133_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(135);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4125)
}

pub fn helper_133_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(136);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4126)
}

pub fn helper_133_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(137);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4127)
}

pub fn helper_133_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(138);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4128)
}

pub fn helper_133_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(139);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4129)
}

pub fn helper_133_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(140);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4130)
}

pub fn helper_133_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(141);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4131)
}

pub fn helper_133_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(142);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4132)
}

pub fn helper_133_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(143);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4133)
}

pub fn helper_133_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(144);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4134)
}

pub fn helper_133_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(145);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4135)
}

pub fn helper_133_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(146);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4136)
}

pub fn helper_133_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(147);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4137)
}

pub fn helper_133_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(148);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4138)
}

pub fn helper_133_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(149);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4139)
}

pub fn helper_133_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(150);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4140)
}

pub fn helper_133_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(151);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4141)
}

pub fn helper_133_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(152);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4142)
}

pub fn helper_133_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(153);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4143)
}

pub fn helper_133_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(154);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4144)
}

pub fn helper_133_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(155);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4145)
}

pub fn helper_133_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(156);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4146)
}

pub fn helper_133_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(157);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4147)
}

pub fn helper_133_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(158);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4148)
}

pub fn helper_133_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(159);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4149)
}

pub fn helper_133_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(160);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4150)
}

pub fn helper_133_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(161);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4151)
}

pub fn helper_133_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(162);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4152)
}

pub fn helper_133_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(163);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4153)
}

pub fn helper_133_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(164);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4154)
}

pub fn helper_133_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(165);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4155)
}

pub fn helper_133_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(166);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4156)
}

pub fn helper_133_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(167);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4157)
}

pub fn helper_133_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(168);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4158)
}
