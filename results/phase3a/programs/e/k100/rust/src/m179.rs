pub fn mix_179(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(196);
    acc = helper_179_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4043);
    acc = helper_179_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4044);
    acc = helper_179_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4045);
    acc = helper_179_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4046);
    acc = helper_179_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4047);
    acc = helper_179_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4048);
    acc = helper_179_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4049);
    acc = helper_179_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4050);
    acc = helper_179_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4051);
    acc = helper_179_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4052);
    acc = helper_179_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4053);
    acc = helper_179_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4054);
    acc = helper_179_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4055);
    acc = helper_179_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4056);
    acc = helper_179_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4057);
    acc = helper_179_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4058);
    acc = helper_179_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4059);
    acc = helper_179_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4060);
    acc = helper_179_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4061);
    acc = helper_179_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4062);
    acc = helper_179_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4063);
    acc = helper_179_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4064);
    acc = helper_179_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4065);
    acc = helper_179_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4066);
    acc = helper_179_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4067);
    acc = helper_179_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4068);
    acc = helper_179_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4069);
    acc = helper_179_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4070);
    acc = helper_179_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4071);
    acc = helper_179_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4072);
    acc = helper_179_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4073);
    acc = helper_179_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4074);
    acc = helper_179_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4075);
    acc = helper_179_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4076);
    acc = helper_179_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4077);
    acc = helper_179_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4078);
    acc
}

pub fn helper_179_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(179);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5549)
}

pub fn helper_179_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(180);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5550)
}

pub fn helper_179_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(181);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5551)
}

pub fn helper_179_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(182);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5552)
}

pub fn helper_179_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(183);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5553)
}

pub fn helper_179_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(184);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5554)
}

pub fn helper_179_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(185);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5555)
}

pub fn helper_179_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(186);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5556)
}

pub fn helper_179_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(187);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5557)
}

pub fn helper_179_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(188);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5558)
}

pub fn helper_179_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(189);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5559)
}

pub fn helper_179_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(190);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5560)
}

pub fn helper_179_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(191);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5561)
}

pub fn helper_179_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(192);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5562)
}

pub fn helper_179_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(193);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5563)
}

pub fn helper_179_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(194);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5564)
}

pub fn helper_179_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(195);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5565)
}

pub fn helper_179_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(196);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5566)
}

pub fn helper_179_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(197);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5567)
}

pub fn helper_179_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(198);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5568)
}

pub fn helper_179_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(199);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5569)
}

pub fn helper_179_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(200);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5570)
}

pub fn helper_179_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(201);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5571)
}

pub fn helper_179_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(202);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5572)
}

pub fn helper_179_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(203);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5573)
}

pub fn helper_179_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(204);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5574)
}

pub fn helper_179_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(205);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5575)
}

pub fn helper_179_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(206);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5576)
}

pub fn helper_179_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(207);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5577)
}

pub fn helper_179_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(208);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5578)
}

pub fn helper_179_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(209);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5579)
}

pub fn helper_179_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(210);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5580)
}

pub fn helper_179_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(211);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5581)
}

pub fn helper_179_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(212);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5582)
}

pub fn helper_179_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(213);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5583)
}

pub fn helper_179_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(214);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5584)
}
