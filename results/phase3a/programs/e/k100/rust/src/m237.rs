pub fn mix_237(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(254);
    acc = helper_237_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5029);
    acc = helper_237_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5030);
    acc = helper_237_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5031);
    acc = helper_237_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5032);
    acc = helper_237_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5033);
    acc = helper_237_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5034);
    acc = helper_237_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5035);
    acc = helper_237_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5036);
    acc = helper_237_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5037);
    acc = helper_237_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5038);
    acc = helper_237_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5039);
    acc = helper_237_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5040);
    acc = helper_237_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5041);
    acc = helper_237_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5042);
    acc = helper_237_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5043);
    acc = helper_237_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5044);
    acc = helper_237_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5045);
    acc = helper_237_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5046);
    acc = helper_237_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5047);
    acc = helper_237_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5048);
    acc = helper_237_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5049);
    acc = helper_237_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5050);
    acc = helper_237_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5051);
    acc = helper_237_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5052);
    acc = helper_237_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5053);
    acc = helper_237_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5054);
    acc = helper_237_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5055);
    acc = helper_237_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5056);
    acc = helper_237_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5057);
    acc = helper_237_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5058);
    acc = helper_237_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5059);
    acc = helper_237_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5060);
    acc = helper_237_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5061);
    acc = helper_237_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5062);
    acc = helper_237_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5063);
    acc = helper_237_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5064);
    acc
}

pub fn helper_237_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(237);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7347)
}

pub fn helper_237_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(238);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7348)
}

pub fn helper_237_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(239);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7349)
}

pub fn helper_237_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(240);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7350)
}

pub fn helper_237_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(241);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7351)
}

pub fn helper_237_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(242);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7352)
}

pub fn helper_237_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(243);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7353)
}

pub fn helper_237_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(244);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7354)
}

pub fn helper_237_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(245);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7355)
}

pub fn helper_237_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(246);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7356)
}

pub fn helper_237_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(247);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7357)
}

pub fn helper_237_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(248);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7358)
}

pub fn helper_237_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(249);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7359)
}

pub fn helper_237_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(250);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7360)
}

pub fn helper_237_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(251);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7361)
}

pub fn helper_237_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(252);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7362)
}

pub fn helper_237_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(253);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7363)
}

pub fn helper_237_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(254);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7364)
}

pub fn helper_237_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(255);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7365)
}

pub fn helper_237_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(256);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7366)
}

pub fn helper_237_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(257);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7367)
}

pub fn helper_237_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(258);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7368)
}

pub fn helper_237_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(259);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7369)
}

pub fn helper_237_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(260);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7370)
}

pub fn helper_237_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(261);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7371)
}

pub fn helper_237_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(262);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7372)
}

pub fn helper_237_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(263);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7373)
}

pub fn helper_237_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(264);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7374)
}

pub fn helper_237_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(265);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7375)
}

pub fn helper_237_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(266);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7376)
}

pub fn helper_237_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(267);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7377)
}

pub fn helper_237_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(268);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7378)
}

pub fn helper_237_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(269);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7379)
}

pub fn helper_237_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(270);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7380)
}

pub fn helper_237_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(271);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7381)
}

pub fn helper_237_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(272);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7382)
}
