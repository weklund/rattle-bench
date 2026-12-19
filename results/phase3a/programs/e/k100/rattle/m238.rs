pub fn mix_238(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(255);
    acc = helper_238_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5046);
    acc = helper_238_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5047);
    acc = helper_238_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5048);
    acc = helper_238_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5049);
    acc = helper_238_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5050);
    acc = helper_238_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5051);
    acc = helper_238_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5052);
    acc = helper_238_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5053);
    acc = helper_238_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5054);
    acc = helper_238_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5055);
    acc = helper_238_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5056);
    acc = helper_238_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5057);
    acc = helper_238_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5058);
    acc = helper_238_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5059);
    acc = helper_238_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5060);
    acc = helper_238_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5061);
    acc = helper_238_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5062);
    acc = helper_238_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5063);
    acc = helper_238_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5064);
    acc = helper_238_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5065);
    acc = helper_238_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5066);
    acc = helper_238_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5067);
    acc = helper_238_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5068);
    acc = helper_238_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5069);
    acc = helper_238_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5070);
    acc = helper_238_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5071);
    acc = helper_238_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5072);
    acc = helper_238_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5073);
    acc = helper_238_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5074);
    acc = helper_238_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5075);
    acc = helper_238_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5076);
    acc = helper_238_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5077);
    acc = helper_238_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5078);
    acc = helper_238_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5079);
    acc = helper_238_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5080);
    acc = helper_238_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5081);
    acc
}

pub fn helper_238_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(238);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7378)
}

pub fn helper_238_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(239);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7379)
}

pub fn helper_238_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(240);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7380)
}

pub fn helper_238_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(241);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7381)
}

pub fn helper_238_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(242);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7382)
}

pub fn helper_238_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(243);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7383)
}

pub fn helper_238_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(244);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7384)
}

pub fn helper_238_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(245);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7385)
}

pub fn helper_238_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(246);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7386)
}

pub fn helper_238_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(247);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7387)
}

pub fn helper_238_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(248);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7388)
}

pub fn helper_238_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(249);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7389)
}

pub fn helper_238_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(250);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7390)
}

pub fn helper_238_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(251);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7391)
}

pub fn helper_238_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(252);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7392)
}

pub fn helper_238_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(253);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7393)
}

pub fn helper_238_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(254);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7394)
}

pub fn helper_238_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(255);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7395)
}

pub fn helper_238_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(256);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7396)
}

pub fn helper_238_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(257);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7397)
}

pub fn helper_238_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(258);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7398)
}

pub fn helper_238_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(259);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7399)
}

pub fn helper_238_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(260);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7400)
}

pub fn helper_238_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(261);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7401)
}

pub fn helper_238_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(262);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7402)
}

pub fn helper_238_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(263);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7403)
}

pub fn helper_238_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(264);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7404)
}

pub fn helper_238_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(265);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7405)
}

pub fn helper_238_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(266);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7406)
}

pub fn helper_238_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(267);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7407)
}

pub fn helper_238_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(268);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7408)
}

pub fn helper_238_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(269);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7409)
}

pub fn helper_238_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(270);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7410)
}

pub fn helper_238_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(271);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7411)
}

pub fn helper_238_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(272);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7412)
}

pub fn helper_238_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(273);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7413)
}
