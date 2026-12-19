pub fn mix_244(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(261);
    acc = helper_244_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5148);
    acc = helper_244_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5149);
    acc = helper_244_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5150);
    acc = helper_244_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5151);
    acc = helper_244_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5152);
    acc = helper_244_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5153);
    acc = helper_244_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5154);
    acc = helper_244_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5155);
    acc = helper_244_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5156);
    acc = helper_244_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5157);
    acc = helper_244_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5158);
    acc = helper_244_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5159);
    acc = helper_244_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5160);
    acc = helper_244_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5161);
    acc = helper_244_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5162);
    acc = helper_244_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5163);
    acc = helper_244_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5164);
    acc = helper_244_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5165);
    acc = helper_244_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5166);
    acc = helper_244_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5167);
    acc = helper_244_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5168);
    acc = helper_244_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5169);
    acc = helper_244_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5170);
    acc = helper_244_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5171);
    acc = helper_244_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5172);
    acc = helper_244_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5173);
    acc = helper_244_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5174);
    acc = helper_244_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5175);
    acc = helper_244_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5176);
    acc = helper_244_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5177);
    acc = helper_244_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5178);
    acc = helper_244_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5179);
    acc = helper_244_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5180);
    acc = helper_244_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5181);
    acc = helper_244_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5182);
    acc = helper_244_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5183);
    acc
}

pub fn helper_244_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(244);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7564)
}

pub fn helper_244_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(245);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7565)
}

pub fn helper_244_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(246);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7566)
}

pub fn helper_244_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(247);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7567)
}

pub fn helper_244_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(248);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7568)
}

pub fn helper_244_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(249);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7569)
}

pub fn helper_244_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(250);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7570)
}

pub fn helper_244_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(251);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7571)
}

pub fn helper_244_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(252);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7572)
}

pub fn helper_244_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(253);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7573)
}

pub fn helper_244_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(254);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7574)
}

pub fn helper_244_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(255);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7575)
}

pub fn helper_244_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(256);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7576)
}

pub fn helper_244_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(257);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7577)
}

pub fn helper_244_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(258);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7578)
}

pub fn helper_244_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(259);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7579)
}

pub fn helper_244_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(260);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7580)
}

pub fn helper_244_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(261);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7581)
}

pub fn helper_244_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(262);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7582)
}

pub fn helper_244_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(263);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7583)
}

pub fn helper_244_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(264);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7584)
}

pub fn helper_244_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(265);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7585)
}

pub fn helper_244_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(266);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7586)
}

pub fn helper_244_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(267);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7587)
}

pub fn helper_244_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(268);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7588)
}

pub fn helper_244_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(269);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7589)
}

pub fn helper_244_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(270);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7590)
}

pub fn helper_244_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(271);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7591)
}

pub fn helper_244_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(272);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7592)
}

pub fn helper_244_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(273);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7593)
}

pub fn helper_244_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(274);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7594)
}

pub fn helper_244_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(275);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7595)
}

pub fn helper_244_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(276);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7596)
}

pub fn helper_244_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(277);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7597)
}

pub fn helper_244_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(278);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7598)
}

pub fn helper_244_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(279);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7599)
}
