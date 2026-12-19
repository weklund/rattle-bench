pub fn mix_235(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(252);
    acc = helper_235_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4995);
    acc = helper_235_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4996);
    acc = helper_235_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4997);
    acc = helper_235_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4998);
    acc = helper_235_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4999);
    acc = helper_235_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5000);
    acc = helper_235_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5001);
    acc = helper_235_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5002);
    acc = helper_235_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5003);
    acc = helper_235_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5004);
    acc = helper_235_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5005);
    acc = helper_235_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5006);
    acc = helper_235_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5007);
    acc = helper_235_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5008);
    acc = helper_235_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5009);
    acc = helper_235_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5010);
    acc = helper_235_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5011);
    acc = helper_235_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5012);
    acc = helper_235_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5013);
    acc = helper_235_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5014);
    acc = helper_235_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5015);
    acc = helper_235_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5016);
    acc = helper_235_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5017);
    acc = helper_235_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5018);
    acc = helper_235_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5019);
    acc = helper_235_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5020);
    acc = helper_235_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5021);
    acc = helper_235_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5022);
    acc = helper_235_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5023);
    acc = helper_235_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5024);
    acc = helper_235_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5025);
    acc = helper_235_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5026);
    acc = helper_235_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5027);
    acc = helper_235_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5028);
    acc = helper_235_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5029);
    acc = helper_235_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5030);
    acc
}

pub fn helper_235_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(235);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7285)
}

pub fn helper_235_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(236);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7286)
}

pub fn helper_235_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(237);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7287)
}

pub fn helper_235_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(238);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7288)
}

pub fn helper_235_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(239);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7289)
}

pub fn helper_235_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(240);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7290)
}

pub fn helper_235_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(241);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7291)
}

pub fn helper_235_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(242);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7292)
}

pub fn helper_235_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(243);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7293)
}

pub fn helper_235_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(244);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7294)
}

pub fn helper_235_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(245);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7295)
}

pub fn helper_235_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(246);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7296)
}

pub fn helper_235_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(247);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7297)
}

pub fn helper_235_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(248);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7298)
}

pub fn helper_235_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(249);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7299)
}

pub fn helper_235_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(250);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7300)
}

pub fn helper_235_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(251);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7301)
}

pub fn helper_235_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(252);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7302)
}

pub fn helper_235_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(253);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7303)
}

pub fn helper_235_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(254);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7304)
}

pub fn helper_235_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(255);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7305)
}

pub fn helper_235_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(256);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7306)
}

pub fn helper_235_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(257);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7307)
}

pub fn helper_235_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(258);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7308)
}

pub fn helper_235_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(259);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7309)
}

pub fn helper_235_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(260);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7310)
}

pub fn helper_235_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(261);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7311)
}

pub fn helper_235_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(262);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7312)
}

pub fn helper_235_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(263);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7313)
}

pub fn helper_235_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(264);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7314)
}

pub fn helper_235_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(265);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7315)
}

pub fn helper_235_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(266);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7316)
}

pub fn helper_235_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(267);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7317)
}

pub fn helper_235_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(268);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7318)
}

pub fn helper_235_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(269);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7319)
}

pub fn helper_235_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(270);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7320)
}
