pub fn mix_230(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(247);
    acc = helper_230_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4910);
    acc = helper_230_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4911);
    acc = helper_230_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4912);
    acc = helper_230_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4913);
    acc = helper_230_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4914);
    acc = helper_230_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4915);
    acc = helper_230_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4916);
    acc = helper_230_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4917);
    acc = helper_230_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4918);
    acc = helper_230_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4919);
    acc = helper_230_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4920);
    acc = helper_230_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4921);
    acc = helper_230_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4922);
    acc = helper_230_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4923);
    acc = helper_230_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4924);
    acc = helper_230_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4925);
    acc = helper_230_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4926);
    acc = helper_230_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4927);
    acc = helper_230_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4928);
    acc = helper_230_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4929);
    acc = helper_230_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4930);
    acc = helper_230_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4931);
    acc = helper_230_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4932);
    acc = helper_230_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4933);
    acc = helper_230_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4934);
    acc = helper_230_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4935);
    acc = helper_230_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4936);
    acc = helper_230_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4937);
    acc = helper_230_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4938);
    acc = helper_230_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4939);
    acc = helper_230_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4940);
    acc = helper_230_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4941);
    acc = helper_230_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4942);
    acc = helper_230_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4943);
    acc = helper_230_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4944);
    acc = helper_230_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4945);
    acc
}

pub fn helper_230_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(230);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7130)
}

pub fn helper_230_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(231);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7131)
}

pub fn helper_230_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(232);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7132)
}

pub fn helper_230_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(233);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7133)
}

pub fn helper_230_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(234);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7134)
}

pub fn helper_230_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(235);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7135)
}

pub fn helper_230_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(236);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7136)
}

pub fn helper_230_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(237);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7137)
}

pub fn helper_230_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(238);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7138)
}

pub fn helper_230_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(239);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7139)
}

pub fn helper_230_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(240);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7140)
}

pub fn helper_230_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(241);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7141)
}

pub fn helper_230_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(242);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7142)
}

pub fn helper_230_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(243);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7143)
}

pub fn helper_230_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(244);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7144)
}

pub fn helper_230_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(245);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7145)
}

pub fn helper_230_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(246);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7146)
}

pub fn helper_230_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(247);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7147)
}

pub fn helper_230_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(248);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7148)
}

pub fn helper_230_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(249);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7149)
}

pub fn helper_230_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(250);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7150)
}

pub fn helper_230_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(251);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7151)
}

pub fn helper_230_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(252);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7152)
}

pub fn helper_230_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(253);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7153)
}

pub fn helper_230_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(254);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7154)
}

pub fn helper_230_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(255);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7155)
}

pub fn helper_230_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(256);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7156)
}

pub fn helper_230_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(257);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7157)
}

pub fn helper_230_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(258);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7158)
}

pub fn helper_230_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(259);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7159)
}

pub fn helper_230_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(260);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7160)
}

pub fn helper_230_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(261);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7161)
}

pub fn helper_230_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(262);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7162)
}

pub fn helper_230_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(263);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7163)
}

pub fn helper_230_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(264);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7164)
}

pub fn helper_230_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(265);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7165)
}
