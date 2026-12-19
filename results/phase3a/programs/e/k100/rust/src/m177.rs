pub fn mix_177(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(194);
    acc = helper_177_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4009);
    acc = helper_177_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4010);
    acc = helper_177_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4011);
    acc = helper_177_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4012);
    acc = helper_177_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4013);
    acc = helper_177_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4014);
    acc = helper_177_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4015);
    acc = helper_177_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4016);
    acc = helper_177_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4017);
    acc = helper_177_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4018);
    acc = helper_177_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4019);
    acc = helper_177_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4020);
    acc = helper_177_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4021);
    acc = helper_177_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4022);
    acc = helper_177_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4023);
    acc = helper_177_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4024);
    acc = helper_177_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4025);
    acc = helper_177_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4026);
    acc = helper_177_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4027);
    acc = helper_177_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4028);
    acc = helper_177_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4029);
    acc = helper_177_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4030);
    acc = helper_177_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4031);
    acc = helper_177_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4032);
    acc = helper_177_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4033);
    acc = helper_177_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4034);
    acc = helper_177_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4035);
    acc = helper_177_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4036);
    acc = helper_177_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4037);
    acc = helper_177_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4038);
    acc = helper_177_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4039);
    acc = helper_177_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4040);
    acc = helper_177_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4041);
    acc = helper_177_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4042);
    acc = helper_177_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4043);
    acc = helper_177_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4044);
    acc
}

pub fn helper_177_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(177);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5487)
}

pub fn helper_177_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(178);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5488)
}

pub fn helper_177_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(179);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5489)
}

pub fn helper_177_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(180);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5490)
}

pub fn helper_177_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(181);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5491)
}

pub fn helper_177_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(182);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5492)
}

pub fn helper_177_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(183);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5493)
}

pub fn helper_177_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(184);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5494)
}

pub fn helper_177_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(185);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5495)
}

pub fn helper_177_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(186);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5496)
}

pub fn helper_177_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(187);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5497)
}

pub fn helper_177_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(188);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5498)
}

pub fn helper_177_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(189);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5499)
}

pub fn helper_177_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(190);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5500)
}

pub fn helper_177_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(191);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5501)
}

pub fn helper_177_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(192);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5502)
}

pub fn helper_177_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(193);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5503)
}

pub fn helper_177_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(194);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5504)
}

pub fn helper_177_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(195);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5505)
}

pub fn helper_177_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(196);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5506)
}

pub fn helper_177_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(197);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5507)
}

pub fn helper_177_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(198);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5508)
}

pub fn helper_177_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(199);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5509)
}

pub fn helper_177_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(200);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5510)
}

pub fn helper_177_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(201);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5511)
}

pub fn helper_177_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(202);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5512)
}

pub fn helper_177_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(203);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5513)
}

pub fn helper_177_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(204);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5514)
}

pub fn helper_177_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(205);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5515)
}

pub fn helper_177_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(206);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5516)
}

pub fn helper_177_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(207);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5517)
}

pub fn helper_177_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(208);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5518)
}

pub fn helper_177_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(209);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5519)
}

pub fn helper_177_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(210);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5520)
}

pub fn helper_177_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(211);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5521)
}

pub fn helper_177_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(212);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5522)
}
