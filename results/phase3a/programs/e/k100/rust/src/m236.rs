pub fn mix_236(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(253);
    acc = helper_236_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5012);
    acc = helper_236_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5013);
    acc = helper_236_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5014);
    acc = helper_236_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5015);
    acc = helper_236_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5016);
    acc = helper_236_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5017);
    acc = helper_236_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5018);
    acc = helper_236_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5019);
    acc = helper_236_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5020);
    acc = helper_236_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5021);
    acc = helper_236_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5022);
    acc = helper_236_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5023);
    acc = helper_236_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5024);
    acc = helper_236_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5025);
    acc = helper_236_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5026);
    acc = helper_236_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5027);
    acc = helper_236_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5028);
    acc = helper_236_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5029);
    acc = helper_236_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5030);
    acc = helper_236_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5031);
    acc = helper_236_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5032);
    acc = helper_236_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5033);
    acc = helper_236_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5034);
    acc = helper_236_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5035);
    acc = helper_236_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5036);
    acc = helper_236_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5037);
    acc = helper_236_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5038);
    acc = helper_236_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5039);
    acc = helper_236_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5040);
    acc = helper_236_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5041);
    acc = helper_236_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5042);
    acc = helper_236_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5043);
    acc = helper_236_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5044);
    acc = helper_236_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5045);
    acc = helper_236_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5046);
    acc = helper_236_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5047);
    acc
}

pub fn helper_236_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(236);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7316)
}

pub fn helper_236_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(237);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7317)
}

pub fn helper_236_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(238);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7318)
}

pub fn helper_236_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(239);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7319)
}

pub fn helper_236_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(240);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7320)
}

pub fn helper_236_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(241);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7321)
}

pub fn helper_236_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(242);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7322)
}

pub fn helper_236_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(243);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7323)
}

pub fn helper_236_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(244);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7324)
}

pub fn helper_236_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(245);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7325)
}

pub fn helper_236_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(246);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7326)
}

pub fn helper_236_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(247);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7327)
}

pub fn helper_236_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(248);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7328)
}

pub fn helper_236_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(249);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7329)
}

pub fn helper_236_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(250);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7330)
}

pub fn helper_236_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(251);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7331)
}

pub fn helper_236_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(252);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7332)
}

pub fn helper_236_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(253);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7333)
}

pub fn helper_236_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(254);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7334)
}

pub fn helper_236_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(255);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7335)
}

pub fn helper_236_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(256);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7336)
}

pub fn helper_236_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(257);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7337)
}

pub fn helper_236_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(258);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7338)
}

pub fn helper_236_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(259);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7339)
}

pub fn helper_236_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(260);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7340)
}

pub fn helper_236_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(261);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7341)
}

pub fn helper_236_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(262);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7342)
}

pub fn helper_236_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(263);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7343)
}

pub fn helper_236_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(264);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7344)
}

pub fn helper_236_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(265);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7345)
}

pub fn helper_236_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(266);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7346)
}

pub fn helper_236_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(267);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7347)
}

pub fn helper_236_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(268);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7348)
}

pub fn helper_236_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(269);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7349)
}

pub fn helper_236_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(270);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7350)
}

pub fn helper_236_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(271);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7351)
}
