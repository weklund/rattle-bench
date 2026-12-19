pub fn mix_8(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(25);
    acc = helper_8_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1136);
    acc = helper_8_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1137);
    acc = helper_8_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1138);
    acc = helper_8_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1139);
    acc = helper_8_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1140);
    acc = helper_8_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1141);
    acc = helper_8_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1142);
    acc = helper_8_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1143);
    acc = helper_8_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1144);
    acc = helper_8_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1145);
    acc = helper_8_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1146);
    acc = helper_8_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1147);
    acc = helper_8_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1148);
    acc = helper_8_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1149);
    acc = helper_8_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1150);
    acc = helper_8_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1151);
    acc = helper_8_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1152);
    acc = helper_8_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1153);
    acc = helper_8_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1154);
    acc = helper_8_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1155);
    acc = helper_8_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1156);
    acc = helper_8_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1157);
    acc = helper_8_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1158);
    acc = helper_8_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1159);
    acc = helper_8_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1160);
    acc = helper_8_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1161);
    acc = helper_8_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1162);
    acc = helper_8_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1163);
    acc = helper_8_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1164);
    acc = helper_8_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1165);
    acc = helper_8_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1166);
    acc = helper_8_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1167);
    acc = helper_8_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1168);
    acc = helper_8_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1169);
    acc = helper_8_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1170);
    acc = helper_8_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1171);
    acc
}

pub fn helper_8_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(8);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 248)
}

pub fn helper_8_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(9);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 249)
}

pub fn helper_8_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(10);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 250)
}

pub fn helper_8_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(11);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 251)
}

pub fn helper_8_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(12);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 252)
}

pub fn helper_8_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(13);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 253)
}

pub fn helper_8_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(14);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 254)
}

pub fn helper_8_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(15);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 255)
}

pub fn helper_8_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(16);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 256)
}

pub fn helper_8_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(17);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 257)
}

pub fn helper_8_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(18);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 258)
}

pub fn helper_8_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(19);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 259)
}

pub fn helper_8_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(20);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 260)
}

pub fn helper_8_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(21);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 261)
}

pub fn helper_8_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(22);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 262)
}

pub fn helper_8_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(23);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 263)
}

pub fn helper_8_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(24);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 264)
}

pub fn helper_8_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(25);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 265)
}

pub fn helper_8_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(26);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 266)
}

pub fn helper_8_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(27);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 267)
}

pub fn helper_8_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(28);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 268)
}

pub fn helper_8_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(29);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 269)
}

pub fn helper_8_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(30);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 270)
}

pub fn helper_8_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(31);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 271)
}

pub fn helper_8_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(32);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 272)
}

pub fn helper_8_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(33);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 273)
}

pub fn helper_8_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(34);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 274)
}

pub fn helper_8_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(35);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 275)
}

pub fn helper_8_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(36);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 276)
}

pub fn helper_8_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(37);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 277)
}

pub fn helper_8_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(38);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 278)
}

pub fn helper_8_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(39);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 279)
}

pub fn helper_8_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(40);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 280)
}

pub fn helper_8_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(41);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 281)
}

pub fn helper_8_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(42);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 282)
}

pub fn helper_8_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(43);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 283)
}
