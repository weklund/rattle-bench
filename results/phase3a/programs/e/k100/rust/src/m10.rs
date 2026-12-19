pub fn mix_10(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(27);
    acc = helper_10_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1170);
    acc = helper_10_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1171);
    acc = helper_10_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1172);
    acc = helper_10_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1173);
    acc = helper_10_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1174);
    acc = helper_10_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1175);
    acc = helper_10_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1176);
    acc = helper_10_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1177);
    acc = helper_10_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1178);
    acc = helper_10_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1179);
    acc = helper_10_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1180);
    acc = helper_10_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1181);
    acc = helper_10_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1182);
    acc = helper_10_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1183);
    acc = helper_10_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1184);
    acc = helper_10_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1185);
    acc = helper_10_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1186);
    acc = helper_10_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1187);
    acc = helper_10_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1188);
    acc = helper_10_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1189);
    acc = helper_10_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1190);
    acc = helper_10_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1191);
    acc = helper_10_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1192);
    acc = helper_10_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1193);
    acc = helper_10_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1194);
    acc = helper_10_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1195);
    acc = helper_10_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1196);
    acc = helper_10_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1197);
    acc = helper_10_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1198);
    acc = helper_10_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1199);
    acc = helper_10_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1200);
    acc = helper_10_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1201);
    acc = helper_10_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1202);
    acc = helper_10_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1203);
    acc = helper_10_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1204);
    acc = helper_10_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1205);
    acc
}

pub fn helper_10_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(10);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 310)
}

pub fn helper_10_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(11);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 311)
}

pub fn helper_10_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(12);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 312)
}

pub fn helper_10_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(13);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 313)
}

pub fn helper_10_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(14);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 314)
}

pub fn helper_10_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(15);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 315)
}

pub fn helper_10_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(16);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 316)
}

pub fn helper_10_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(17);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 317)
}

pub fn helper_10_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(18);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 318)
}

pub fn helper_10_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(19);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 319)
}

pub fn helper_10_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(20);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 320)
}

pub fn helper_10_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(21);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 321)
}

pub fn helper_10_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(22);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 322)
}

pub fn helper_10_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(23);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 323)
}

pub fn helper_10_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(24);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 324)
}

pub fn helper_10_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(25);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 325)
}

pub fn helper_10_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(26);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 326)
}

pub fn helper_10_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(27);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 327)
}

pub fn helper_10_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(28);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 328)
}

pub fn helper_10_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(29);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 329)
}

pub fn helper_10_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(30);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 330)
}

pub fn helper_10_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(31);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 331)
}

pub fn helper_10_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(32);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 332)
}

pub fn helper_10_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(33);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 333)
}

pub fn helper_10_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(34);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 334)
}

pub fn helper_10_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(35);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 335)
}

pub fn helper_10_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(36);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 336)
}

pub fn helper_10_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(37);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 337)
}

pub fn helper_10_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(38);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 338)
}

pub fn helper_10_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(39);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 339)
}

pub fn helper_10_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(40);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 340)
}

pub fn helper_10_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(41);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 341)
}

pub fn helper_10_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(42);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 342)
}

pub fn helper_10_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(43);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 343)
}

pub fn helper_10_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(44);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 344)
}

pub fn helper_10_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(45);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 345)
}
