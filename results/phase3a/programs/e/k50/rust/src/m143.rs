pub fn mix_143(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(160);
    acc = helper_143_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3431);
    acc = helper_143_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3432);
    acc = helper_143_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3433);
    acc = helper_143_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3434);
    acc = helper_143_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3435);
    acc = helper_143_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3436);
    acc = helper_143_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3437);
    acc = helper_143_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3438);
    acc = helper_143_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3439);
    acc = helper_143_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3440);
    acc = helper_143_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3441);
    acc = helper_143_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3442);
    acc = helper_143_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3443);
    acc = helper_143_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3444);
    acc = helper_143_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3445);
    acc = helper_143_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3446);
    acc = helper_143_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3447);
    acc = helper_143_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3448);
    acc = helper_143_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3449);
    acc = helper_143_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3450);
    acc = helper_143_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3451);
    acc = helper_143_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3452);
    acc = helper_143_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3453);
    acc = helper_143_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3454);
    acc = helper_143_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3455);
    acc = helper_143_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3456);
    acc = helper_143_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3457);
    acc = helper_143_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3458);
    acc = helper_143_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3459);
    acc = helper_143_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3460);
    acc = helper_143_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3461);
    acc = helper_143_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3462);
    acc = helper_143_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3463);
    acc = helper_143_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3464);
    acc = helper_143_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3465);
    acc = helper_143_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3466);
    acc
}

pub fn helper_143_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(143);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4433)
}

pub fn helper_143_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(144);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4434)
}

pub fn helper_143_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(145);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4435)
}

pub fn helper_143_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(146);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4436)
}

pub fn helper_143_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(147);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4437)
}

pub fn helper_143_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(148);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4438)
}

pub fn helper_143_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(149);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4439)
}

pub fn helper_143_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(150);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4440)
}

pub fn helper_143_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(151);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4441)
}

pub fn helper_143_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(152);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4442)
}

pub fn helper_143_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(153);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4443)
}

pub fn helper_143_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(154);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4444)
}

pub fn helper_143_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(155);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4445)
}

pub fn helper_143_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(156);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4446)
}

pub fn helper_143_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(157);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4447)
}

pub fn helper_143_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(158);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4448)
}

pub fn helper_143_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(159);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4449)
}

pub fn helper_143_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(160);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4450)
}

pub fn helper_143_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(161);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4451)
}

pub fn helper_143_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(162);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4452)
}

pub fn helper_143_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(163);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4453)
}

pub fn helper_143_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(164);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4454)
}

pub fn helper_143_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(165);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4455)
}

pub fn helper_143_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(166);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4456)
}

pub fn helper_143_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(167);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4457)
}

pub fn helper_143_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(168);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4458)
}

pub fn helper_143_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(169);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4459)
}

pub fn helper_143_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(170);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4460)
}

pub fn helper_143_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(171);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4461)
}

pub fn helper_143_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(172);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4462)
}

pub fn helper_143_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(173);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4463)
}

pub fn helper_143_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(174);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4464)
}

pub fn helper_143_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(175);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4465)
}

pub fn helper_143_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(176);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4466)
}

pub fn helper_143_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(177);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4467)
}

pub fn helper_143_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(178);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4468)
}
