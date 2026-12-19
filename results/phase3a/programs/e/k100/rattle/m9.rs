pub fn mix_9(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(26);
    acc = helper_9_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1153);
    acc = helper_9_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1154);
    acc = helper_9_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1155);
    acc = helper_9_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1156);
    acc = helper_9_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1157);
    acc = helper_9_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1158);
    acc = helper_9_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1159);
    acc = helper_9_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1160);
    acc = helper_9_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1161);
    acc = helper_9_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1162);
    acc = helper_9_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1163);
    acc = helper_9_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1164);
    acc = helper_9_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1165);
    acc = helper_9_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1166);
    acc = helper_9_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1167);
    acc = helper_9_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1168);
    acc = helper_9_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1169);
    acc = helper_9_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1170);
    acc = helper_9_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1171);
    acc = helper_9_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1172);
    acc = helper_9_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1173);
    acc = helper_9_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1174);
    acc = helper_9_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1175);
    acc = helper_9_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1176);
    acc = helper_9_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1177);
    acc = helper_9_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1178);
    acc = helper_9_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1179);
    acc = helper_9_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1180);
    acc = helper_9_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1181);
    acc = helper_9_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1182);
    acc = helper_9_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1183);
    acc = helper_9_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1184);
    acc = helper_9_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1185);
    acc = helper_9_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1186);
    acc = helper_9_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1187);
    acc = helper_9_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1188);
    acc
}

pub fn helper_9_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(9);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 279)
}

pub fn helper_9_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(10);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 280)
}

pub fn helper_9_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(11);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 281)
}

pub fn helper_9_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(12);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 282)
}

pub fn helper_9_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(13);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 283)
}

pub fn helper_9_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(14);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 284)
}

pub fn helper_9_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(15);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 285)
}

pub fn helper_9_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(16);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 286)
}

pub fn helper_9_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(17);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 287)
}

pub fn helper_9_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(18);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 288)
}

pub fn helper_9_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(19);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 289)
}

pub fn helper_9_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(20);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 290)
}

pub fn helper_9_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(21);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 291)
}

pub fn helper_9_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(22);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 292)
}

pub fn helper_9_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(23);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 293)
}

pub fn helper_9_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(24);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 294)
}

pub fn helper_9_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(25);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 295)
}

pub fn helper_9_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(26);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 296)
}

pub fn helper_9_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(27);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 297)
}

pub fn helper_9_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(28);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 298)
}

pub fn helper_9_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(29);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 299)
}

pub fn helper_9_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(30);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 300)
}

pub fn helper_9_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(31);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 301)
}

pub fn helper_9_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(32);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 302)
}

pub fn helper_9_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(33);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 303)
}

pub fn helper_9_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(34);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 304)
}

pub fn helper_9_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(35);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 305)
}

pub fn helper_9_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(36);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 306)
}

pub fn helper_9_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(37);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 307)
}

pub fn helper_9_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(38);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 308)
}

pub fn helper_9_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(39);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 309)
}

pub fn helper_9_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(40);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 310)
}

pub fn helper_9_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(41);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 311)
}

pub fn helper_9_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(42);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 312)
}

pub fn helper_9_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(43);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 313)
}

pub fn helper_9_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(44);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 314)
}
