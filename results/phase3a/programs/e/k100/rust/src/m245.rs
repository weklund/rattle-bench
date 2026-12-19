pub fn mix_245(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(262);
    acc = helper_245_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5165);
    acc = helper_245_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5166);
    acc = helper_245_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5167);
    acc = helper_245_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5168);
    acc = helper_245_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5169);
    acc = helper_245_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5170);
    acc = helper_245_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5171);
    acc = helper_245_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5172);
    acc = helper_245_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5173);
    acc = helper_245_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5174);
    acc = helper_245_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5175);
    acc = helper_245_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5176);
    acc = helper_245_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5177);
    acc = helper_245_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5178);
    acc = helper_245_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5179);
    acc = helper_245_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5180);
    acc = helper_245_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5181);
    acc = helper_245_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5182);
    acc = helper_245_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5183);
    acc = helper_245_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5184);
    acc = helper_245_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5185);
    acc = helper_245_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5186);
    acc = helper_245_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5187);
    acc = helper_245_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5188);
    acc = helper_245_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5189);
    acc = helper_245_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5190);
    acc = helper_245_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5191);
    acc = helper_245_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5192);
    acc = helper_245_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5193);
    acc = helper_245_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5194);
    acc = helper_245_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5195);
    acc = helper_245_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5196);
    acc = helper_245_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5197);
    acc = helper_245_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5198);
    acc = helper_245_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5199);
    acc = helper_245_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5200);
    acc
}

pub fn helper_245_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(245);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7595)
}

pub fn helper_245_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(246);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7596)
}

pub fn helper_245_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(247);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7597)
}

pub fn helper_245_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(248);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7598)
}

pub fn helper_245_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(249);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7599)
}

pub fn helper_245_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(250);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7600)
}

pub fn helper_245_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(251);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7601)
}

pub fn helper_245_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(252);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7602)
}

pub fn helper_245_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(253);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7603)
}

pub fn helper_245_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(254);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7604)
}

pub fn helper_245_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(255);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7605)
}

pub fn helper_245_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(256);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7606)
}

pub fn helper_245_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(257);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7607)
}

pub fn helper_245_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(258);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7608)
}

pub fn helper_245_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(259);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7609)
}

pub fn helper_245_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(260);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7610)
}

pub fn helper_245_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(261);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7611)
}

pub fn helper_245_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(262);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7612)
}

pub fn helper_245_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(263);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7613)
}

pub fn helper_245_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(264);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7614)
}

pub fn helper_245_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(265);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7615)
}

pub fn helper_245_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(266);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7616)
}

pub fn helper_245_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(267);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7617)
}

pub fn helper_245_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(268);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7618)
}

pub fn helper_245_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(269);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7619)
}

pub fn helper_245_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(270);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7620)
}

pub fn helper_245_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(271);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7621)
}

pub fn helper_245_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(272);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7622)
}

pub fn helper_245_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(273);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7623)
}

pub fn helper_245_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(274);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7624)
}

pub fn helper_245_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(275);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7625)
}

pub fn helper_245_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(276);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7626)
}

pub fn helper_245_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(277);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7627)
}

pub fn helper_245_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(278);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7628)
}

pub fn helper_245_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(279);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7629)
}

pub fn helper_245_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(280);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7630)
}
