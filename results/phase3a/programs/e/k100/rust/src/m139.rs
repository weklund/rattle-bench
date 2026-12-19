pub fn mix_139(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(156);
    acc = helper_139_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3363);
    acc = helper_139_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3364);
    acc = helper_139_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3365);
    acc = helper_139_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3366);
    acc = helper_139_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3367);
    acc = helper_139_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3368);
    acc = helper_139_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3369);
    acc = helper_139_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3370);
    acc = helper_139_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3371);
    acc = helper_139_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3372);
    acc = helper_139_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3373);
    acc = helper_139_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3374);
    acc = helper_139_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3375);
    acc = helper_139_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3376);
    acc = helper_139_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3377);
    acc = helper_139_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3378);
    acc = helper_139_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3379);
    acc = helper_139_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3380);
    acc = helper_139_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3381);
    acc = helper_139_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3382);
    acc = helper_139_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3383);
    acc = helper_139_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3384);
    acc = helper_139_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3385);
    acc = helper_139_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3386);
    acc = helper_139_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3387);
    acc = helper_139_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3388);
    acc = helper_139_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3389);
    acc = helper_139_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3390);
    acc = helper_139_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3391);
    acc = helper_139_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3392);
    acc = helper_139_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3393);
    acc = helper_139_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3394);
    acc = helper_139_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3395);
    acc = helper_139_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3396);
    acc = helper_139_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3397);
    acc = helper_139_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3398);
    acc
}

pub fn helper_139_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(139);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4309)
}

pub fn helper_139_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(140);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4310)
}

pub fn helper_139_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(141);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4311)
}

pub fn helper_139_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(142);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4312)
}

pub fn helper_139_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(143);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4313)
}

pub fn helper_139_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(144);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4314)
}

pub fn helper_139_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(145);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4315)
}

pub fn helper_139_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(146);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4316)
}

pub fn helper_139_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(147);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4317)
}

pub fn helper_139_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(148);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4318)
}

pub fn helper_139_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(149);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4319)
}

pub fn helper_139_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(150);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4320)
}

pub fn helper_139_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(151);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4321)
}

pub fn helper_139_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(152);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4322)
}

pub fn helper_139_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(153);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4323)
}

pub fn helper_139_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(154);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4324)
}

pub fn helper_139_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(155);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4325)
}

pub fn helper_139_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(156);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4326)
}

pub fn helper_139_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(157);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4327)
}

pub fn helper_139_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(158);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4328)
}

pub fn helper_139_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(159);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4329)
}

pub fn helper_139_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(160);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4330)
}

pub fn helper_139_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(161);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4331)
}

pub fn helper_139_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(162);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4332)
}

pub fn helper_139_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(163);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4333)
}

pub fn helper_139_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(164);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4334)
}

pub fn helper_139_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(165);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4335)
}

pub fn helper_139_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(166);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4336)
}

pub fn helper_139_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(167);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4337)
}

pub fn helper_139_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(168);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4338)
}

pub fn helper_139_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(169);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4339)
}

pub fn helper_139_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(170);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4340)
}

pub fn helper_139_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(171);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4341)
}

pub fn helper_139_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(172);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4342)
}

pub fn helper_139_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(173);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4343)
}

pub fn helper_139_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(174);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4344)
}
