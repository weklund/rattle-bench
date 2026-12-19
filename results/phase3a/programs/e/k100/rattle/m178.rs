pub fn mix_178(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(195);
    acc = helper_178_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4026);
    acc = helper_178_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4027);
    acc = helper_178_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4028);
    acc = helper_178_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4029);
    acc = helper_178_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4030);
    acc = helper_178_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4031);
    acc = helper_178_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4032);
    acc = helper_178_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4033);
    acc = helper_178_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4034);
    acc = helper_178_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4035);
    acc = helper_178_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4036);
    acc = helper_178_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4037);
    acc = helper_178_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4038);
    acc = helper_178_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4039);
    acc = helper_178_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4040);
    acc = helper_178_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4041);
    acc = helper_178_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4042);
    acc = helper_178_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4043);
    acc = helper_178_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4044);
    acc = helper_178_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4045);
    acc = helper_178_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4046);
    acc = helper_178_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4047);
    acc = helper_178_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4048);
    acc = helper_178_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4049);
    acc = helper_178_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4050);
    acc = helper_178_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4051);
    acc = helper_178_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4052);
    acc = helper_178_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4053);
    acc = helper_178_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4054);
    acc = helper_178_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4055);
    acc = helper_178_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4056);
    acc = helper_178_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4057);
    acc = helper_178_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4058);
    acc = helper_178_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4059);
    acc = helper_178_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4060);
    acc = helper_178_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4061);
    acc
}

pub fn helper_178_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(178);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5518)
}

pub fn helper_178_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(179);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5519)
}

pub fn helper_178_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(180);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5520)
}

pub fn helper_178_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(181);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5521)
}

pub fn helper_178_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(182);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5522)
}

pub fn helper_178_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(183);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5523)
}

pub fn helper_178_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(184);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5524)
}

pub fn helper_178_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(185);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5525)
}

pub fn helper_178_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(186);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5526)
}

pub fn helper_178_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(187);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5527)
}

pub fn helper_178_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(188);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5528)
}

pub fn helper_178_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(189);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5529)
}

pub fn helper_178_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(190);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5530)
}

pub fn helper_178_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(191);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5531)
}

pub fn helper_178_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(192);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5532)
}

pub fn helper_178_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(193);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5533)
}

pub fn helper_178_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(194);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5534)
}

pub fn helper_178_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(195);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5535)
}

pub fn helper_178_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(196);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5536)
}

pub fn helper_178_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(197);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5537)
}

pub fn helper_178_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(198);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5538)
}

pub fn helper_178_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(199);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5539)
}

pub fn helper_178_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(200);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5540)
}

pub fn helper_178_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(201);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5541)
}

pub fn helper_178_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(202);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5542)
}

pub fn helper_178_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(203);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5543)
}

pub fn helper_178_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(204);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5544)
}

pub fn helper_178_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(205);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5545)
}

pub fn helper_178_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(206);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5546)
}

pub fn helper_178_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(207);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5547)
}

pub fn helper_178_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(208);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5548)
}

pub fn helper_178_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(209);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5549)
}

pub fn helper_178_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(210);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5550)
}

pub fn helper_178_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(211);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5551)
}

pub fn helper_178_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(212);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5552)
}

pub fn helper_178_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(213);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5553)
}
