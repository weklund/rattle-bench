pub fn mix_176(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(193);
    acc = helper_176_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3992);
    acc = helper_176_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3993);
    acc = helper_176_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3994);
    acc = helper_176_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3995);
    acc = helper_176_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3996);
    acc = helper_176_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3997);
    acc = helper_176_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3998);
    acc = helper_176_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3999);
    acc = helper_176_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4000);
    acc = helper_176_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4001);
    acc = helper_176_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4002);
    acc = helper_176_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4003);
    acc = helper_176_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4004);
    acc = helper_176_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4005);
    acc = helper_176_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4006);
    acc = helper_176_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4007);
    acc = helper_176_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4008);
    acc = helper_176_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4009);
    acc = helper_176_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4010);
    acc = helper_176_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4011);
    acc = helper_176_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4012);
    acc = helper_176_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4013);
    acc = helper_176_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4014);
    acc = helper_176_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4015);
    acc = helper_176_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4016);
    acc = helper_176_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4017);
    acc = helper_176_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4018);
    acc = helper_176_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4019);
    acc = helper_176_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4020);
    acc = helper_176_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4021);
    acc = helper_176_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4022);
    acc = helper_176_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4023);
    acc = helper_176_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4024);
    acc = helper_176_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4025);
    acc = helper_176_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4026);
    acc = helper_176_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4027);
    acc
}

pub fn helper_176_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(176);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5456)
}

pub fn helper_176_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(177);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5457)
}

pub fn helper_176_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(178);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5458)
}

pub fn helper_176_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(179);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5459)
}

pub fn helper_176_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(180);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5460)
}

pub fn helper_176_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(181);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5461)
}

pub fn helper_176_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(182);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5462)
}

pub fn helper_176_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(183);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5463)
}

pub fn helper_176_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(184);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5464)
}

pub fn helper_176_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(185);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5465)
}

pub fn helper_176_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(186);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5466)
}

pub fn helper_176_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(187);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5467)
}

pub fn helper_176_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(188);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5468)
}

pub fn helper_176_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(189);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5469)
}

pub fn helper_176_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(190);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5470)
}

pub fn helper_176_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(191);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5471)
}

pub fn helper_176_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(192);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5472)
}

pub fn helper_176_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(193);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5473)
}

pub fn helper_176_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(194);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5474)
}

pub fn helper_176_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(195);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5475)
}

pub fn helper_176_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(196);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5476)
}

pub fn helper_176_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(197);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5477)
}

pub fn helper_176_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(198);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5478)
}

pub fn helper_176_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(199);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5479)
}

pub fn helper_176_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(200);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5480)
}

pub fn helper_176_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(201);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5481)
}

pub fn helper_176_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(202);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5482)
}

pub fn helper_176_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(203);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5483)
}

pub fn helper_176_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(204);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5484)
}

pub fn helper_176_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(205);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5485)
}

pub fn helper_176_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(206);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5486)
}

pub fn helper_176_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(207);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5487)
}

pub fn helper_176_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(208);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5488)
}

pub fn helper_176_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(209);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5489)
}

pub fn helper_176_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(210);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5490)
}

pub fn helper_176_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(211);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5491)
}
