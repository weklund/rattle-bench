pub fn mix_228(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(245);
    acc = helper_228_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4876);
    acc = helper_228_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4877);
    acc = helper_228_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4878);
    acc = helper_228_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4879);
    acc = helper_228_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4880);
    acc = helper_228_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4881);
    acc = helper_228_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4882);
    acc = helper_228_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4883);
    acc = helper_228_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4884);
    acc = helper_228_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4885);
    acc = helper_228_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4886);
    acc = helper_228_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4887);
    acc = helper_228_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4888);
    acc = helper_228_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4889);
    acc = helper_228_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4890);
    acc = helper_228_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4891);
    acc = helper_228_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4892);
    acc = helper_228_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4893);
    acc = helper_228_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4894);
    acc = helper_228_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4895);
    acc = helper_228_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4896);
    acc = helper_228_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4897);
    acc = helper_228_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4898);
    acc = helper_228_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4899);
    acc = helper_228_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4900);
    acc = helper_228_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4901);
    acc = helper_228_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4902);
    acc = helper_228_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4903);
    acc = helper_228_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4904);
    acc = helper_228_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4905);
    acc = helper_228_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4906);
    acc = helper_228_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4907);
    acc = helper_228_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4908);
    acc = helper_228_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4909);
    acc = helper_228_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4910);
    acc = helper_228_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4911);
    acc
}

pub fn helper_228_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(228);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7068)
}

pub fn helper_228_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(229);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7069)
}

pub fn helper_228_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(230);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7070)
}

pub fn helper_228_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(231);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7071)
}

pub fn helper_228_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(232);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7072)
}

pub fn helper_228_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(233);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7073)
}

pub fn helper_228_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(234);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7074)
}

pub fn helper_228_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(235);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7075)
}

pub fn helper_228_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(236);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7076)
}

pub fn helper_228_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(237);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7077)
}

pub fn helper_228_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(238);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7078)
}

pub fn helper_228_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(239);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7079)
}

pub fn helper_228_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(240);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7080)
}

pub fn helper_228_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(241);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7081)
}

pub fn helper_228_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(242);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7082)
}

pub fn helper_228_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(243);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7083)
}

pub fn helper_228_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(244);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7084)
}

pub fn helper_228_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(245);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7085)
}

pub fn helper_228_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(246);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7086)
}

pub fn helper_228_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(247);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7087)
}

pub fn helper_228_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(248);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7088)
}

pub fn helper_228_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(249);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7089)
}

pub fn helper_228_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(250);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7090)
}

pub fn helper_228_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(251);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7091)
}

pub fn helper_228_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(252);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7092)
}

pub fn helper_228_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(253);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7093)
}

pub fn helper_228_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(254);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7094)
}

pub fn helper_228_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(255);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7095)
}

pub fn helper_228_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(256);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7096)
}

pub fn helper_228_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(257);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7097)
}

pub fn helper_228_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(258);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7098)
}

pub fn helper_228_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(259);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7099)
}

pub fn helper_228_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(260);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7100)
}

pub fn helper_228_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(261);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7101)
}

pub fn helper_228_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(262);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7102)
}

pub fn helper_228_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(263);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7103)
}
