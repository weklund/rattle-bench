pub fn mix_7(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(24);
    acc = helper_7_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1119);
    acc = helper_7_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1120);
    acc = helper_7_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1121);
    acc = helper_7_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1122);
    acc = helper_7_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1123);
    acc = helper_7_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1124);
    acc = helper_7_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1125);
    acc = helper_7_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1126);
    acc = helper_7_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1127);
    acc = helper_7_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1128);
    acc = helper_7_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1129);
    acc = helper_7_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1130);
    acc = helper_7_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1131);
    acc = helper_7_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1132);
    acc = helper_7_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1133);
    acc = helper_7_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1134);
    acc = helper_7_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1135);
    acc = helper_7_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1136);
    acc = helper_7_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1137);
    acc = helper_7_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1138);
    acc = helper_7_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1139);
    acc = helper_7_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1140);
    acc = helper_7_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1141);
    acc = helper_7_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1142);
    acc = helper_7_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1143);
    acc = helper_7_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1144);
    acc = helper_7_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1145);
    acc = helper_7_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1146);
    acc = helper_7_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1147);
    acc = helper_7_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1148);
    acc = helper_7_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1149);
    acc = helper_7_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1150);
    acc = helper_7_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1151);
    acc = helper_7_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1152);
    acc = helper_7_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1153);
    acc = helper_7_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1154);
    acc
}

pub fn helper_7_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(7);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 217)
}

pub fn helper_7_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(8);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 218)
}

pub fn helper_7_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(9);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 219)
}

pub fn helper_7_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(10);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 220)
}

pub fn helper_7_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(11);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 221)
}

pub fn helper_7_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(12);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 222)
}

pub fn helper_7_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(13);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 223)
}

pub fn helper_7_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(14);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 224)
}

pub fn helper_7_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(15);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 225)
}

pub fn helper_7_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(16);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 226)
}

pub fn helper_7_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(17);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 227)
}

pub fn helper_7_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(18);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 228)
}

pub fn helper_7_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(19);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 229)
}

pub fn helper_7_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(20);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 230)
}

pub fn helper_7_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(21);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 231)
}

pub fn helper_7_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(22);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 232)
}

pub fn helper_7_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(23);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 233)
}

pub fn helper_7_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(24);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 234)
}

pub fn helper_7_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(25);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 235)
}

pub fn helper_7_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(26);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 236)
}

pub fn helper_7_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(27);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 237)
}

pub fn helper_7_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(28);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 238)
}

pub fn helper_7_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(29);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 239)
}

pub fn helper_7_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(30);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 240)
}

pub fn helper_7_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(31);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 241)
}

pub fn helper_7_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(32);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 242)
}

pub fn helper_7_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(33);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 243)
}

pub fn helper_7_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(34);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 244)
}

pub fn helper_7_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(35);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 245)
}

pub fn helper_7_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(36);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 246)
}

pub fn helper_7_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(37);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 247)
}

pub fn helper_7_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(38);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 248)
}

pub fn helper_7_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(39);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 249)
}

pub fn helper_7_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(40);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 250)
}

pub fn helper_7_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(41);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 251)
}

pub fn helper_7_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(42);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 252)
}
