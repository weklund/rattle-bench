pub fn mix_229(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(246);
    acc = helper_229_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4893);
    acc = helper_229_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4894);
    acc = helper_229_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4895);
    acc = helper_229_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4896);
    acc = helper_229_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4897);
    acc = helper_229_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4898);
    acc = helper_229_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4899);
    acc = helper_229_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4900);
    acc = helper_229_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4901);
    acc = helper_229_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4902);
    acc = helper_229_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4903);
    acc = helper_229_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4904);
    acc = helper_229_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4905);
    acc = helper_229_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4906);
    acc = helper_229_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4907);
    acc = helper_229_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4908);
    acc = helper_229_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4909);
    acc = helper_229_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4910);
    acc = helper_229_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4911);
    acc = helper_229_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4912);
    acc = helper_229_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4913);
    acc = helper_229_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4914);
    acc = helper_229_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4915);
    acc = helper_229_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4916);
    acc = helper_229_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4917);
    acc = helper_229_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4918);
    acc = helper_229_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4919);
    acc = helper_229_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4920);
    acc = helper_229_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4921);
    acc = helper_229_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4922);
    acc = helper_229_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4923);
    acc = helper_229_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4924);
    acc = helper_229_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4925);
    acc = helper_229_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4926);
    acc = helper_229_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4927);
    acc = helper_229_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4928);
    acc
}

pub fn helper_229_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(229);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7099)
}

pub fn helper_229_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(230);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7100)
}

pub fn helper_229_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(231);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7101)
}

pub fn helper_229_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(232);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7102)
}

pub fn helper_229_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(233);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7103)
}

pub fn helper_229_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(234);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7104)
}

pub fn helper_229_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(235);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7105)
}

pub fn helper_229_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(236);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7106)
}

pub fn helper_229_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(237);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7107)
}

pub fn helper_229_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(238);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7108)
}

pub fn helper_229_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(239);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7109)
}

pub fn helper_229_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(240);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7110)
}

pub fn helper_229_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(241);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7111)
}

pub fn helper_229_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(242);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7112)
}

pub fn helper_229_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(243);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7113)
}

pub fn helper_229_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(244);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7114)
}

pub fn helper_229_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(245);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7115)
}

pub fn helper_229_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(246);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7116)
}

pub fn helper_229_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(247);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7117)
}

pub fn helper_229_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(248);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7118)
}

pub fn helper_229_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(249);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7119)
}

pub fn helper_229_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(250);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7120)
}

pub fn helper_229_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(251);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7121)
}

pub fn helper_229_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(252);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7122)
}

pub fn helper_229_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(253);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7123)
}

pub fn helper_229_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(254);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7124)
}

pub fn helper_229_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(255);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7125)
}

pub fn helper_229_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(256);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7126)
}

pub fn helper_229_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(257);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7127)
}

pub fn helper_229_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(258);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7128)
}

pub fn helper_229_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(259);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7129)
}

pub fn helper_229_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(260);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7130)
}

pub fn helper_229_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(261);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7131)
}

pub fn helper_229_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(262);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7132)
}

pub fn helper_229_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(263);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7133)
}

pub fn helper_229_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(264);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7134)
}
