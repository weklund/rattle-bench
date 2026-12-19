pub fn mix_146(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(163);
    acc = helper_146_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3482);
    acc = helper_146_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3483);
    acc = helper_146_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3484);
    acc = helper_146_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3485);
    acc = helper_146_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3486);
    acc = helper_146_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3487);
    acc = helper_146_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3488);
    acc = helper_146_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3489);
    acc = helper_146_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3490);
    acc = helper_146_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3491);
    acc = helper_146_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3492);
    acc = helper_146_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3493);
    acc = helper_146_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3494);
    acc = helper_146_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3495);
    acc = helper_146_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3496);
    acc = helper_146_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3497);
    acc = helper_146_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3498);
    acc = helper_146_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3499);
    acc = helper_146_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3500);
    acc = helper_146_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3501);
    acc = helper_146_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3502);
    acc = helper_146_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3503);
    acc = helper_146_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3504);
    acc = helper_146_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3505);
    acc = helper_146_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3506);
    acc = helper_146_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3507);
    acc = helper_146_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3508);
    acc = helper_146_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3509);
    acc = helper_146_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3510);
    acc = helper_146_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3511);
    acc = helper_146_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3512);
    acc = helper_146_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3513);
    acc = helper_146_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3514);
    acc = helper_146_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3515);
    acc = helper_146_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3516);
    acc = helper_146_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3517);
    acc
}

pub fn helper_146_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(146);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4526)
}

pub fn helper_146_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(147);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4527)
}

pub fn helper_146_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(148);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4528)
}

pub fn helper_146_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(149);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4529)
}

pub fn helper_146_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(150);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4530)
}

pub fn helper_146_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(151);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4531)
}

pub fn helper_146_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(152);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4532)
}

pub fn helper_146_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(153);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4533)
}

pub fn helper_146_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(154);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4534)
}

pub fn helper_146_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(155);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4535)
}

pub fn helper_146_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(156);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4536)
}

pub fn helper_146_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(157);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4537)
}

pub fn helper_146_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(158);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4538)
}

pub fn helper_146_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(159);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4539)
}

pub fn helper_146_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(160);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4540)
}

pub fn helper_146_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(161);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4541)
}

pub fn helper_146_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(162);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4542)
}

pub fn helper_146_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(163);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4543)
}

pub fn helper_146_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(164);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4544)
}

pub fn helper_146_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(165);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4545)
}

pub fn helper_146_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(166);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4546)
}

pub fn helper_146_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(167);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4547)
}

pub fn helper_146_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(168);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4548)
}

pub fn helper_146_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(169);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4549)
}

pub fn helper_146_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(170);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4550)
}

pub fn helper_146_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(171);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4551)
}

pub fn helper_146_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(172);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4552)
}

pub fn helper_146_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(173);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4553)
}

pub fn helper_146_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(174);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4554)
}

pub fn helper_146_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(175);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4555)
}

pub fn helper_146_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(176);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4556)
}

pub fn helper_146_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(177);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4557)
}

pub fn helper_146_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(178);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4558)
}

pub fn helper_146_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(179);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4559)
}

pub fn helper_146_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(180);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4560)
}

pub fn helper_146_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(181);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4561)
}
