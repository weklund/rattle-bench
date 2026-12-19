pub fn mix_11(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(28);
    acc = helper_11_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1187);
    acc = helper_11_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1188);
    acc = helper_11_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1189);
    acc = helper_11_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1190);
    acc = helper_11_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1191);
    acc = helper_11_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1192);
    acc = helper_11_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1193);
    acc = helper_11_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1194);
    acc = helper_11_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1195);
    acc = helper_11_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1196);
    acc = helper_11_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1197);
    acc = helper_11_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1198);
    acc = helper_11_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1199);
    acc = helper_11_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1200);
    acc = helper_11_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1201);
    acc = helper_11_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1202);
    acc = helper_11_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1203);
    acc = helper_11_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1204);
    acc = helper_11_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1205);
    acc = helper_11_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1206);
    acc = helper_11_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1207);
    acc = helper_11_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1208);
    acc = helper_11_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1209);
    acc = helper_11_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1210);
    acc = helper_11_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1211);
    acc = helper_11_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1212);
    acc = helper_11_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1213);
    acc = helper_11_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1214);
    acc = helper_11_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1215);
    acc = helper_11_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1216);
    acc = helper_11_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1217);
    acc = helper_11_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1218);
    acc = helper_11_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1219);
    acc = helper_11_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1220);
    acc = helper_11_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1221);
    acc = helper_11_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1222);
    acc
}

pub fn helper_11_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(11);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 341)
}

pub fn helper_11_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(12);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 342)
}

pub fn helper_11_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(13);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 343)
}

pub fn helper_11_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(14);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 344)
}

pub fn helper_11_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(15);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 345)
}

pub fn helper_11_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(16);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 346)
}

pub fn helper_11_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(17);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 347)
}

pub fn helper_11_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(18);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 348)
}

pub fn helper_11_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(19);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 349)
}

pub fn helper_11_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(20);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 350)
}

pub fn helper_11_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(21);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 351)
}

pub fn helper_11_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(22);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 352)
}

pub fn helper_11_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(23);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 353)
}

pub fn helper_11_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(24);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 354)
}

pub fn helper_11_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(25);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 355)
}

pub fn helper_11_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(26);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 356)
}

pub fn helper_11_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(27);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 357)
}

pub fn helper_11_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(28);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 358)
}

pub fn helper_11_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(29);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 359)
}

pub fn helper_11_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(30);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 360)
}

pub fn helper_11_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(31);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 361)
}

pub fn helper_11_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(32);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 362)
}

pub fn helper_11_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(33);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 363)
}

pub fn helper_11_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(34);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 364)
}

pub fn helper_11_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(35);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 365)
}

pub fn helper_11_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(36);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 366)
}

pub fn helper_11_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(37);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 367)
}

pub fn helper_11_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(38);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 368)
}

pub fn helper_11_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(39);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 369)
}

pub fn helper_11_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(40);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 370)
}

pub fn helper_11_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(41);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 371)
}

pub fn helper_11_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(42);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 372)
}

pub fn helper_11_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(43);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 373)
}

pub fn helper_11_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(44);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 374)
}

pub fn helper_11_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(45);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 375)
}

pub fn helper_11_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(46);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 376)
}
