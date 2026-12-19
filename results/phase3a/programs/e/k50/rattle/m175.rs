pub fn mix_175(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(192);
    acc = helper_175_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3975);
    acc = helper_175_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3976);
    acc = helper_175_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3977);
    acc = helper_175_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3978);
    acc = helper_175_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3979);
    acc = helper_175_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3980);
    acc = helper_175_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3981);
    acc = helper_175_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3982);
    acc = helper_175_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3983);
    acc = helper_175_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3984);
    acc = helper_175_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3985);
    acc = helper_175_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3986);
    acc = helper_175_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3987);
    acc = helper_175_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3988);
    acc = helper_175_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3989);
    acc = helper_175_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3990);
    acc = helper_175_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3991);
    acc = helper_175_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3992);
    acc = helper_175_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3993);
    acc = helper_175_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3994);
    acc = helper_175_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3995);
    acc = helper_175_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3996);
    acc = helper_175_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3997);
    acc = helper_175_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3998);
    acc = helper_175_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3999);
    acc = helper_175_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4000);
    acc = helper_175_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4001);
    acc = helper_175_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4002);
    acc = helper_175_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4003);
    acc = helper_175_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4004);
    acc = helper_175_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4005);
    acc = helper_175_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4006);
    acc = helper_175_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4007);
    acc = helper_175_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4008);
    acc = helper_175_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4009);
    acc = helper_175_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4010);
    acc
}

pub fn helper_175_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(175);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5425)
}

pub fn helper_175_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(176);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5426)
}

pub fn helper_175_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(177);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5427)
}

pub fn helper_175_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(178);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5428)
}

pub fn helper_175_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(179);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5429)
}

pub fn helper_175_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(180);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5430)
}

pub fn helper_175_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(181);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5431)
}

pub fn helper_175_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(182);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5432)
}

pub fn helper_175_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(183);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5433)
}

pub fn helper_175_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(184);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5434)
}

pub fn helper_175_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(185);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5435)
}

pub fn helper_175_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(186);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5436)
}

pub fn helper_175_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(187);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5437)
}

pub fn helper_175_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(188);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5438)
}

pub fn helper_175_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(189);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5439)
}

pub fn helper_175_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(190);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5440)
}

pub fn helper_175_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(191);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5441)
}

pub fn helper_175_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(192);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5442)
}

pub fn helper_175_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(193);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5443)
}

pub fn helper_175_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(194);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5444)
}

pub fn helper_175_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(195);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5445)
}

pub fn helper_175_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(196);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5446)
}

pub fn helper_175_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(197);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5447)
}

pub fn helper_175_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(198);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5448)
}

pub fn helper_175_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(199);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5449)
}

pub fn helper_175_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(200);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5450)
}

pub fn helper_175_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(201);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5451)
}

pub fn helper_175_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(202);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5452)
}

pub fn helper_175_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(203);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5453)
}

pub fn helper_175_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(204);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5454)
}

pub fn helper_175_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(205);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5455)
}

pub fn helper_175_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(206);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5456)
}

pub fn helper_175_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(207);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5457)
}

pub fn helper_175_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(208);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5458)
}

pub fn helper_175_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(209);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5459)
}

pub fn helper_175_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(210);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5460)
}
