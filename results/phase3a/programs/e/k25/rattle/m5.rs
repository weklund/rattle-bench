pub fn mix_5(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(22);
    acc = helper_5_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1085);
    acc = helper_5_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1086);
    acc = helper_5_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1087);
    acc = helper_5_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1088);
    acc = helper_5_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1089);
    acc = helper_5_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1090);
    acc = helper_5_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1091);
    acc = helper_5_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1092);
    acc = helper_5_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1093);
    acc = helper_5_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1094);
    acc = helper_5_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1095);
    acc = helper_5_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1096);
    acc = helper_5_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1097);
    acc = helper_5_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1098);
    acc = helper_5_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1099);
    acc = helper_5_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1100);
    acc = helper_5_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1101);
    acc = helper_5_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1102);
    acc = helper_5_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1103);
    acc = helper_5_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1104);
    acc = helper_5_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1105);
    acc = helper_5_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1106);
    acc = helper_5_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1107);
    acc = helper_5_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1108);
    acc = helper_5_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1109);
    acc = helper_5_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1110);
    acc = helper_5_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1111);
    acc = helper_5_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1112);
    acc = helper_5_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1113);
    acc = helper_5_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1114);
    acc = helper_5_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1115);
    acc = helper_5_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1116);
    acc = helper_5_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1117);
    acc = helper_5_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1118);
    acc = helper_5_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1119);
    acc = helper_5_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1120);
    acc
}

pub fn helper_5_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(5);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 155)
}

pub fn helper_5_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(6);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 156)
}

pub fn helper_5_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(7);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 157)
}

pub fn helper_5_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(8);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 158)
}

pub fn helper_5_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(9);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 159)
}

pub fn helper_5_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(10);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 160)
}

pub fn helper_5_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(11);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 161)
}

pub fn helper_5_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(12);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 162)
}

pub fn helper_5_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(13);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 163)
}

pub fn helper_5_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(14);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 164)
}

pub fn helper_5_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(15);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 165)
}

pub fn helper_5_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(16);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 166)
}

pub fn helper_5_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(17);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 167)
}

pub fn helper_5_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(18);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 168)
}

pub fn helper_5_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(19);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 169)
}

pub fn helper_5_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(20);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 170)
}

pub fn helper_5_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(21);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 171)
}

pub fn helper_5_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(22);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 172)
}

pub fn helper_5_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(23);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 173)
}

pub fn helper_5_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(24);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 174)
}

pub fn helper_5_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(25);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 175)
}

pub fn helper_5_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(26);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 176)
}

pub fn helper_5_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(27);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 177)
}

pub fn helper_5_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(28);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 178)
}

pub fn helper_5_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(29);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 179)
}

pub fn helper_5_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(30);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 180)
}

pub fn helper_5_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(31);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 181)
}

pub fn helper_5_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(32);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 182)
}

pub fn helper_5_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(33);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 183)
}

pub fn helper_5_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(34);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 184)
}

pub fn helper_5_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(35);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 185)
}

pub fn helper_5_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(36);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 186)
}

pub fn helper_5_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(37);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 187)
}

pub fn helper_5_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(38);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 188)
}

pub fn helper_5_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(39);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 189)
}

pub fn helper_5_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(40);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 190)
}
