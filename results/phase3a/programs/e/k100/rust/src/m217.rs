pub fn mix_217(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(234);
    acc = helper_217_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4689);
    acc = helper_217_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4690);
    acc = helper_217_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4691);
    acc = helper_217_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4692);
    acc = helper_217_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4693);
    acc = helper_217_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4694);
    acc = helper_217_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4695);
    acc = helper_217_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4696);
    acc = helper_217_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4697);
    acc = helper_217_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4698);
    acc = helper_217_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4699);
    acc = helper_217_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4700);
    acc = helper_217_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4701);
    acc = helper_217_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4702);
    acc = helper_217_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4703);
    acc = helper_217_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4704);
    acc = helper_217_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4705);
    acc = helper_217_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4706);
    acc = helper_217_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4707);
    acc = helper_217_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4708);
    acc = helper_217_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4709);
    acc = helper_217_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4710);
    acc = helper_217_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4711);
    acc = helper_217_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4712);
    acc = helper_217_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4713);
    acc = helper_217_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4714);
    acc = helper_217_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4715);
    acc = helper_217_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4716);
    acc = helper_217_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4717);
    acc = helper_217_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4718);
    acc = helper_217_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4719);
    acc = helper_217_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4720);
    acc = helper_217_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4721);
    acc = helper_217_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4722);
    acc = helper_217_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4723);
    acc = helper_217_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4724);
    acc
}

pub fn helper_217_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(217);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6727)
}

pub fn helper_217_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(218);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6728)
}

pub fn helper_217_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(219);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6729)
}

pub fn helper_217_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(220);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6730)
}

pub fn helper_217_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(221);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6731)
}

pub fn helper_217_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(222);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6732)
}

pub fn helper_217_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(223);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6733)
}

pub fn helper_217_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(224);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6734)
}

pub fn helper_217_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(225);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6735)
}

pub fn helper_217_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(226);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6736)
}

pub fn helper_217_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(227);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6737)
}

pub fn helper_217_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(228);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6738)
}

pub fn helper_217_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(229);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6739)
}

pub fn helper_217_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(230);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6740)
}

pub fn helper_217_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(231);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6741)
}

pub fn helper_217_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(232);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6742)
}

pub fn helper_217_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(233);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6743)
}

pub fn helper_217_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(234);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6744)
}

pub fn helper_217_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(235);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6745)
}

pub fn helper_217_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(236);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6746)
}

pub fn helper_217_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(237);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6747)
}

pub fn helper_217_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(238);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6748)
}

pub fn helper_217_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(239);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6749)
}

pub fn helper_217_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(240);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6750)
}

pub fn helper_217_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(241);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6751)
}

pub fn helper_217_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(242);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6752)
}

pub fn helper_217_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(243);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6753)
}

pub fn helper_217_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(244);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6754)
}

pub fn helper_217_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(245);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6755)
}

pub fn helper_217_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(246);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6756)
}

pub fn helper_217_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(247);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6757)
}

pub fn helper_217_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(248);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6758)
}

pub fn helper_217_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(249);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6759)
}

pub fn helper_217_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(250);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6760)
}

pub fn helper_217_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(251);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6761)
}

pub fn helper_217_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(252);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6762)
}
