pub fn mix_6(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(23);
    acc = helper_6_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1102);
    acc = helper_6_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1103);
    acc = helper_6_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1104);
    acc = helper_6_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1105);
    acc = helper_6_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1106);
    acc = helper_6_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1107);
    acc = helper_6_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1108);
    acc = helper_6_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1109);
    acc = helper_6_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1110);
    acc = helper_6_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1111);
    acc = helper_6_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1112);
    acc = helper_6_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1113);
    acc = helper_6_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1114);
    acc = helper_6_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1115);
    acc = helper_6_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1116);
    acc = helper_6_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1117);
    acc = helper_6_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1118);
    acc = helper_6_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1119);
    acc = helper_6_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1120);
    acc = helper_6_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1121);
    acc = helper_6_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1122);
    acc = helper_6_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1123);
    acc = helper_6_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1124);
    acc = helper_6_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1125);
    acc = helper_6_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1126);
    acc = helper_6_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1127);
    acc = helper_6_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1128);
    acc = helper_6_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1129);
    acc = helper_6_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1130);
    acc = helper_6_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1131);
    acc = helper_6_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1132);
    acc = helper_6_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1133);
    acc = helper_6_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1134);
    acc = helper_6_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1135);
    acc = helper_6_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1136);
    acc = helper_6_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1137);
    acc
}

pub fn helper_6_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(6);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 186)
}

pub fn helper_6_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(7);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 187)
}

pub fn helper_6_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(8);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 188)
}

pub fn helper_6_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(9);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 189)
}

pub fn helper_6_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(10);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 190)
}

pub fn helper_6_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(11);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 191)
}

pub fn helper_6_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(12);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 192)
}

pub fn helper_6_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(13);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 193)
}

pub fn helper_6_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(14);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 194)
}

pub fn helper_6_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(15);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 195)
}

pub fn helper_6_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(16);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 196)
}

pub fn helper_6_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(17);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 197)
}

pub fn helper_6_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(18);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 198)
}

pub fn helper_6_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(19);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 199)
}

pub fn helper_6_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(20);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 200)
}

pub fn helper_6_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(21);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 201)
}

pub fn helper_6_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(22);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 202)
}

pub fn helper_6_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(23);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 203)
}

pub fn helper_6_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(24);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 204)
}

pub fn helper_6_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(25);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 205)
}

pub fn helper_6_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(26);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 206)
}

pub fn helper_6_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(27);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 207)
}

pub fn helper_6_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(28);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 208)
}

pub fn helper_6_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(29);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 209)
}

pub fn helper_6_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(30);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 210)
}

pub fn helper_6_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(31);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 211)
}

pub fn helper_6_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(32);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 212)
}

pub fn helper_6_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(33);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 213)
}

pub fn helper_6_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(34);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 214)
}

pub fn helper_6_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(35);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 215)
}

pub fn helper_6_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(36);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 216)
}

pub fn helper_6_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(37);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 217)
}

pub fn helper_6_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(38);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 218)
}

pub fn helper_6_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(39);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 219)
}

pub fn helper_6_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(40);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 220)
}

pub fn helper_6_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(41);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 221)
}
