pub fn mix_234(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(251);
    acc = helper_234_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4978);
    acc = helper_234_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4979);
    acc = helper_234_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4980);
    acc = helper_234_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4981);
    acc = helper_234_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4982);
    acc = helper_234_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4983);
    acc = helper_234_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4984);
    acc = helper_234_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4985);
    acc = helper_234_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4986);
    acc = helper_234_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4987);
    acc = helper_234_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4988);
    acc = helper_234_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4989);
    acc = helper_234_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4990);
    acc = helper_234_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4991);
    acc = helper_234_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4992);
    acc = helper_234_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4993);
    acc = helper_234_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4994);
    acc = helper_234_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4995);
    acc = helper_234_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4996);
    acc = helper_234_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4997);
    acc = helper_234_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4998);
    acc = helper_234_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4999);
    acc = helper_234_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5000);
    acc = helper_234_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5001);
    acc = helper_234_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5002);
    acc = helper_234_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5003);
    acc = helper_234_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5004);
    acc = helper_234_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5005);
    acc = helper_234_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5006);
    acc = helper_234_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5007);
    acc = helper_234_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5008);
    acc = helper_234_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5009);
    acc = helper_234_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5010);
    acc = helper_234_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5011);
    acc = helper_234_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5012);
    acc = helper_234_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5013);
    acc
}

pub fn helper_234_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(234);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7254)
}

pub fn helper_234_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(235);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7255)
}

pub fn helper_234_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(236);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7256)
}

pub fn helper_234_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(237);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7257)
}

pub fn helper_234_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(238);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7258)
}

pub fn helper_234_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(239);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7259)
}

pub fn helper_234_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(240);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7260)
}

pub fn helper_234_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(241);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7261)
}

pub fn helper_234_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(242);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7262)
}

pub fn helper_234_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(243);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7263)
}

pub fn helper_234_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(244);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7264)
}

pub fn helper_234_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(245);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7265)
}

pub fn helper_234_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(246);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7266)
}

pub fn helper_234_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(247);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7267)
}

pub fn helper_234_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(248);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7268)
}

pub fn helper_234_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(249);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7269)
}

pub fn helper_234_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(250);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7270)
}

pub fn helper_234_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(251);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7271)
}

pub fn helper_234_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(252);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7272)
}

pub fn helper_234_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(253);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7273)
}

pub fn helper_234_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(254);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7274)
}

pub fn helper_234_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(255);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7275)
}

pub fn helper_234_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(256);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7276)
}

pub fn helper_234_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(257);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7277)
}

pub fn helper_234_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(258);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7278)
}

pub fn helper_234_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(259);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7279)
}

pub fn helper_234_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(260);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7280)
}

pub fn helper_234_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(261);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7281)
}

pub fn helper_234_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(262);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7282)
}

pub fn helper_234_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(263);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7283)
}

pub fn helper_234_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(264);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7284)
}

pub fn helper_234_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(265);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7285)
}

pub fn helper_234_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(266);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7286)
}

pub fn helper_234_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(267);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7287)
}

pub fn helper_234_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(268);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7288)
}

pub fn helper_234_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(269);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7289)
}
