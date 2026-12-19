pub fn mix_145(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(162);
    acc = helper_145_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3465);
    acc = helper_145_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3466);
    acc = helper_145_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3467);
    acc = helper_145_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3468);
    acc = helper_145_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3469);
    acc = helper_145_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3470);
    acc = helper_145_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3471);
    acc = helper_145_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3472);
    acc = helper_145_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3473);
    acc = helper_145_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3474);
    acc = helper_145_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3475);
    acc = helper_145_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3476);
    acc = helper_145_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3477);
    acc = helper_145_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3478);
    acc = helper_145_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3479);
    acc = helper_145_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3480);
    acc = helper_145_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3481);
    acc = helper_145_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3482);
    acc = helper_145_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3483);
    acc = helper_145_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3484);
    acc = helper_145_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3485);
    acc = helper_145_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3486);
    acc = helper_145_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3487);
    acc = helper_145_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3488);
    acc = helper_145_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3489);
    acc = helper_145_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3490);
    acc = helper_145_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3491);
    acc = helper_145_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3492);
    acc = helper_145_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3493);
    acc = helper_145_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3494);
    acc = helper_145_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3495);
    acc = helper_145_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3496);
    acc = helper_145_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3497);
    acc = helper_145_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3498);
    acc = helper_145_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3499);
    acc = helper_145_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3500);
    acc
}

pub fn helper_145_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(145);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4495)
}

pub fn helper_145_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(146);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4496)
}

pub fn helper_145_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(147);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4497)
}

pub fn helper_145_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(148);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4498)
}

pub fn helper_145_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(149);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4499)
}

pub fn helper_145_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(150);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4500)
}

pub fn helper_145_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(151);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4501)
}

pub fn helper_145_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(152);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4502)
}

pub fn helper_145_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(153);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4503)
}

pub fn helper_145_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(154);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4504)
}

pub fn helper_145_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(155);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4505)
}

pub fn helper_145_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(156);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4506)
}

pub fn helper_145_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(157);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4507)
}

pub fn helper_145_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(158);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4508)
}

pub fn helper_145_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(159);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4509)
}

pub fn helper_145_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(160);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4510)
}

pub fn helper_145_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(161);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4511)
}

pub fn helper_145_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(162);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4512)
}

pub fn helper_145_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(163);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4513)
}

pub fn helper_145_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(164);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4514)
}

pub fn helper_145_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(165);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4515)
}

pub fn helper_145_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(166);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4516)
}

pub fn helper_145_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(167);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4517)
}

pub fn helper_145_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(168);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4518)
}

pub fn helper_145_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(169);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4519)
}

pub fn helper_145_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(170);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4520)
}

pub fn helper_145_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(171);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4521)
}

pub fn helper_145_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(172);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4522)
}

pub fn helper_145_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(173);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4523)
}

pub fn helper_145_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(174);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4524)
}

pub fn helper_145_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(175);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4525)
}

pub fn helper_145_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(176);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4526)
}

pub fn helper_145_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(177);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4527)
}

pub fn helper_145_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(178);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4528)
}

pub fn helper_145_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(179);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4529)
}

pub fn helper_145_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(180);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4530)
}
