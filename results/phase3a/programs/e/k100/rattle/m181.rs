pub fn mix_181(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(198);
    acc = helper_181_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4077);
    acc = helper_181_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4078);
    acc = helper_181_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4079);
    acc = helper_181_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4080);
    acc = helper_181_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4081);
    acc = helper_181_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4082);
    acc = helper_181_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4083);
    acc = helper_181_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4084);
    acc = helper_181_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4085);
    acc = helper_181_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4086);
    acc = helper_181_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4087);
    acc = helper_181_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4088);
    acc = helper_181_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4089);
    acc = helper_181_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4090);
    acc = helper_181_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4091);
    acc = helper_181_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4092);
    acc = helper_181_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4093);
    acc = helper_181_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4094);
    acc = helper_181_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4095);
    acc = helper_181_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4096);
    acc = helper_181_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4097);
    acc = helper_181_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4098);
    acc = helper_181_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4099);
    acc = helper_181_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4100);
    acc = helper_181_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4101);
    acc = helper_181_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4102);
    acc = helper_181_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4103);
    acc = helper_181_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4104);
    acc = helper_181_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4105);
    acc = helper_181_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4106);
    acc = helper_181_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4107);
    acc = helper_181_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4108);
    acc = helper_181_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4109);
    acc = helper_181_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4110);
    acc = helper_181_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4111);
    acc = helper_181_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4112);
    acc
}

pub fn helper_181_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(181);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5611)
}

pub fn helper_181_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(182);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5612)
}

pub fn helper_181_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(183);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5613)
}

pub fn helper_181_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(184);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5614)
}

pub fn helper_181_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(185);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5615)
}

pub fn helper_181_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(186);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5616)
}

pub fn helper_181_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(187);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5617)
}

pub fn helper_181_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(188);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5618)
}

pub fn helper_181_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(189);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5619)
}

pub fn helper_181_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(190);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5620)
}

pub fn helper_181_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(191);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5621)
}

pub fn helper_181_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(192);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5622)
}

pub fn helper_181_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(193);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5623)
}

pub fn helper_181_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(194);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5624)
}

pub fn helper_181_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(195);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5625)
}

pub fn helper_181_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(196);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5626)
}

pub fn helper_181_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(197);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5627)
}

pub fn helper_181_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(198);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5628)
}

pub fn helper_181_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(199);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5629)
}

pub fn helper_181_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(200);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5630)
}

pub fn helper_181_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(201);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5631)
}

pub fn helper_181_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(202);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5632)
}

pub fn helper_181_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(203);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5633)
}

pub fn helper_181_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(204);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5634)
}

pub fn helper_181_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(205);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5635)
}

pub fn helper_181_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(206);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5636)
}

pub fn helper_181_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(207);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5637)
}

pub fn helper_181_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(208);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5638)
}

pub fn helper_181_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(209);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5639)
}

pub fn helper_181_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(210);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5640)
}

pub fn helper_181_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(211);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5641)
}

pub fn helper_181_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(212);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5642)
}

pub fn helper_181_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(213);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5643)
}

pub fn helper_181_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(214);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5644)
}

pub fn helper_181_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(215);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5645)
}

pub fn helper_181_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(216);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5646)
}
