pub fn mix_239(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(256);
    acc = helper_239_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5063);
    acc = helper_239_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5064);
    acc = helper_239_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5065);
    acc = helper_239_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5066);
    acc = helper_239_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5067);
    acc = helper_239_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5068);
    acc = helper_239_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5069);
    acc = helper_239_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5070);
    acc = helper_239_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5071);
    acc = helper_239_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5072);
    acc = helper_239_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5073);
    acc = helper_239_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5074);
    acc = helper_239_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5075);
    acc = helper_239_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5076);
    acc = helper_239_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5077);
    acc = helper_239_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5078);
    acc = helper_239_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5079);
    acc = helper_239_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5080);
    acc = helper_239_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5081);
    acc = helper_239_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5082);
    acc = helper_239_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5083);
    acc = helper_239_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5084);
    acc = helper_239_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5085);
    acc = helper_239_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5086);
    acc = helper_239_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5087);
    acc = helper_239_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5088);
    acc = helper_239_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5089);
    acc = helper_239_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5090);
    acc = helper_239_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5091);
    acc = helper_239_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5092);
    acc = helper_239_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5093);
    acc = helper_239_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5094);
    acc = helper_239_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5095);
    acc = helper_239_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5096);
    acc = helper_239_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5097);
    acc = helper_239_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5098);
    acc
}

pub fn helper_239_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(239);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7409)
}

pub fn helper_239_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(240);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7410)
}

pub fn helper_239_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(241);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7411)
}

pub fn helper_239_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(242);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7412)
}

pub fn helper_239_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(243);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7413)
}

pub fn helper_239_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(244);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7414)
}

pub fn helper_239_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(245);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7415)
}

pub fn helper_239_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(246);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7416)
}

pub fn helper_239_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(247);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7417)
}

pub fn helper_239_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(248);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7418)
}

pub fn helper_239_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(249);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7419)
}

pub fn helper_239_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(250);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7420)
}

pub fn helper_239_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(251);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7421)
}

pub fn helper_239_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(252);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7422)
}

pub fn helper_239_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(253);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7423)
}

pub fn helper_239_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(254);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7424)
}

pub fn helper_239_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(255);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7425)
}

pub fn helper_239_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(256);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7426)
}

pub fn helper_239_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(257);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7427)
}

pub fn helper_239_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(258);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7428)
}

pub fn helper_239_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(259);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7429)
}

pub fn helper_239_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(260);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7430)
}

pub fn helper_239_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(261);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7431)
}

pub fn helper_239_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(262);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7432)
}

pub fn helper_239_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(263);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7433)
}

pub fn helper_239_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(264);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7434)
}

pub fn helper_239_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(265);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7435)
}

pub fn helper_239_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(266);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7436)
}

pub fn helper_239_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(267);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7437)
}

pub fn helper_239_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(268);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7438)
}

pub fn helper_239_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(269);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7439)
}

pub fn helper_239_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(270);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7440)
}

pub fn helper_239_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(271);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7441)
}

pub fn helper_239_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(272);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7442)
}

pub fn helper_239_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(273);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7443)
}

pub fn helper_239_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(274);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7444)
}
