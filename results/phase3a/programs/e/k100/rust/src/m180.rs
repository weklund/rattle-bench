pub fn mix_180(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(197);
    acc = helper_180_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4060);
    acc = helper_180_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4061);
    acc = helper_180_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4062);
    acc = helper_180_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4063);
    acc = helper_180_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4064);
    acc = helper_180_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4065);
    acc = helper_180_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4066);
    acc = helper_180_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4067);
    acc = helper_180_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4068);
    acc = helper_180_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4069);
    acc = helper_180_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4070);
    acc = helper_180_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4071);
    acc = helper_180_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4072);
    acc = helper_180_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4073);
    acc = helper_180_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4074);
    acc = helper_180_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4075);
    acc = helper_180_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4076);
    acc = helper_180_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4077);
    acc = helper_180_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4078);
    acc = helper_180_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4079);
    acc = helper_180_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4080);
    acc = helper_180_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4081);
    acc = helper_180_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4082);
    acc = helper_180_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4083);
    acc = helper_180_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4084);
    acc = helper_180_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4085);
    acc = helper_180_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4086);
    acc = helper_180_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4087);
    acc = helper_180_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4088);
    acc = helper_180_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4089);
    acc = helper_180_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4090);
    acc = helper_180_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4091);
    acc = helper_180_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4092);
    acc = helper_180_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4093);
    acc = helper_180_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4094);
    acc = helper_180_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4095);
    acc
}

pub fn helper_180_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(180);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5580)
}

pub fn helper_180_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(181);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5581)
}

pub fn helper_180_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(182);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5582)
}

pub fn helper_180_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(183);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5583)
}

pub fn helper_180_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(184);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5584)
}

pub fn helper_180_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(185);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5585)
}

pub fn helper_180_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(186);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5586)
}

pub fn helper_180_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(187);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5587)
}

pub fn helper_180_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(188);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5588)
}

pub fn helper_180_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(189);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5589)
}

pub fn helper_180_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(190);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5590)
}

pub fn helper_180_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(191);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5591)
}

pub fn helper_180_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(192);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5592)
}

pub fn helper_180_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(193);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5593)
}

pub fn helper_180_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(194);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5594)
}

pub fn helper_180_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(195);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5595)
}

pub fn helper_180_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(196);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5596)
}

pub fn helper_180_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(197);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5597)
}

pub fn helper_180_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(198);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5598)
}

pub fn helper_180_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(199);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5599)
}

pub fn helper_180_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(200);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5600)
}

pub fn helper_180_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(201);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5601)
}

pub fn helper_180_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(202);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5602)
}

pub fn helper_180_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(203);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5603)
}

pub fn helper_180_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(204);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5604)
}

pub fn helper_180_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(205);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5605)
}

pub fn helper_180_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(206);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5606)
}

pub fn helper_180_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(207);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5607)
}

pub fn helper_180_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(208);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5608)
}

pub fn helper_180_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(209);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5609)
}

pub fn helper_180_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(210);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5610)
}

pub fn helper_180_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(211);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5611)
}

pub fn helper_180_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(212);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5612)
}

pub fn helper_180_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(213);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5613)
}

pub fn helper_180_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(214);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5614)
}

pub fn helper_180_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(215);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5615)
}
