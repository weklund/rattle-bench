pub fn mix_233(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(250);
    acc = helper_233_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4961);
    acc = helper_233_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4962);
    acc = helper_233_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4963);
    acc = helper_233_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4964);
    acc = helper_233_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4965);
    acc = helper_233_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4966);
    acc = helper_233_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4967);
    acc = helper_233_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4968);
    acc = helper_233_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4969);
    acc = helper_233_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4970);
    acc = helper_233_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4971);
    acc = helper_233_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4972);
    acc = helper_233_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4973);
    acc = helper_233_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4974);
    acc = helper_233_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4975);
    acc = helper_233_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4976);
    acc = helper_233_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4977);
    acc = helper_233_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4978);
    acc = helper_233_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4979);
    acc = helper_233_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4980);
    acc = helper_233_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4981);
    acc = helper_233_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4982);
    acc = helper_233_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4983);
    acc = helper_233_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4984);
    acc = helper_233_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4985);
    acc = helper_233_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4986);
    acc = helper_233_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4987);
    acc = helper_233_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4988);
    acc = helper_233_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4989);
    acc = helper_233_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4990);
    acc = helper_233_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4991);
    acc = helper_233_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4992);
    acc = helper_233_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4993);
    acc = helper_233_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4994);
    acc = helper_233_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4995);
    acc = helper_233_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4996);
    acc
}

pub fn helper_233_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(233);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7223)
}

pub fn helper_233_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(234);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7224)
}

pub fn helper_233_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(235);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7225)
}

pub fn helper_233_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(236);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7226)
}

pub fn helper_233_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(237);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7227)
}

pub fn helper_233_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(238);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7228)
}

pub fn helper_233_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(239);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7229)
}

pub fn helper_233_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(240);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7230)
}

pub fn helper_233_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(241);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7231)
}

pub fn helper_233_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(242);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7232)
}

pub fn helper_233_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(243);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7233)
}

pub fn helper_233_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(244);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7234)
}

pub fn helper_233_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(245);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7235)
}

pub fn helper_233_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(246);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7236)
}

pub fn helper_233_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(247);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7237)
}

pub fn helper_233_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(248);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7238)
}

pub fn helper_233_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(249);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7239)
}

pub fn helper_233_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(250);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7240)
}

pub fn helper_233_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(251);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7241)
}

pub fn helper_233_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(252);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7242)
}

pub fn helper_233_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(253);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7243)
}

pub fn helper_233_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(254);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7244)
}

pub fn helper_233_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(255);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7245)
}

pub fn helper_233_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(256);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7246)
}

pub fn helper_233_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(257);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7247)
}

pub fn helper_233_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(258);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7248)
}

pub fn helper_233_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(259);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7249)
}

pub fn helper_233_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(260);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7250)
}

pub fn helper_233_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(261);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7251)
}

pub fn helper_233_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(262);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7252)
}

pub fn helper_233_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(263);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7253)
}

pub fn helper_233_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(264);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7254)
}

pub fn helper_233_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(265);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7255)
}

pub fn helper_233_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(266);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7256)
}

pub fn helper_233_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(267);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7257)
}

pub fn helper_233_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(268);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7258)
}
