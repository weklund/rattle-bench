pub fn mix_12(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(29);
    acc = helper_12_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1204);
    acc = helper_12_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1205);
    acc = helper_12_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1206);
    acc = helper_12_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1207);
    acc = helper_12_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1208);
    acc = helper_12_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1209);
    acc = helper_12_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1210);
    acc = helper_12_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1211);
    acc = helper_12_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1212);
    acc = helper_12_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1213);
    acc = helper_12_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1214);
    acc = helper_12_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1215);
    acc = helper_12_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1216);
    acc = helper_12_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1217);
    acc = helper_12_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1218);
    acc = helper_12_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1219);
    acc = helper_12_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1220);
    acc = helper_12_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1221);
    acc = helper_12_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1222);
    acc = helper_12_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1223);
    acc = helper_12_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1224);
    acc = helper_12_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1225);
    acc = helper_12_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1226);
    acc = helper_12_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1227);
    acc = helper_12_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1228);
    acc = helper_12_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1229);
    acc = helper_12_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1230);
    acc = helper_12_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1231);
    acc = helper_12_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1232);
    acc = helper_12_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1233);
    acc = helper_12_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1234);
    acc = helper_12_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1235);
    acc = helper_12_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1236);
    acc = helper_12_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1237);
    acc = helper_12_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1238);
    acc = helper_12_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1239);
    acc
}

pub fn helper_12_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(12);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 372)
}

pub fn helper_12_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(13);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 373)
}

pub fn helper_12_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(14);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 374)
}

pub fn helper_12_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(15);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 375)
}

pub fn helper_12_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(16);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 376)
}

pub fn helper_12_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(17);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 377)
}

pub fn helper_12_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(18);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 378)
}

pub fn helper_12_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(19);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 379)
}

pub fn helper_12_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(20);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 380)
}

pub fn helper_12_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(21);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 381)
}

pub fn helper_12_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(22);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 382)
}

pub fn helper_12_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(23);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 383)
}

pub fn helper_12_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(24);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 384)
}

pub fn helper_12_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(25);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 385)
}

pub fn helper_12_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(26);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 386)
}

pub fn helper_12_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(27);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 387)
}

pub fn helper_12_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(28);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 388)
}

pub fn helper_12_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(29);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 389)
}

pub fn helper_12_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(30);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 390)
}

pub fn helper_12_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(31);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 391)
}

pub fn helper_12_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(32);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 392)
}

pub fn helper_12_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(33);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 393)
}

pub fn helper_12_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(34);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 394)
}

pub fn helper_12_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(35);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 395)
}

pub fn helper_12_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(36);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 396)
}

pub fn helper_12_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(37);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 397)
}

pub fn helper_12_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(38);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 398)
}

pub fn helper_12_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(39);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 399)
}

pub fn helper_12_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(40);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 400)
}

pub fn helper_12_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(41);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 401)
}

pub fn helper_12_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(42);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 402)
}

pub fn helper_12_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(43);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 403)
}

pub fn helper_12_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(44);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 404)
}

pub fn helper_12_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(45);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 405)
}

pub fn helper_12_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(46);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 406)
}

pub fn helper_12_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(47);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 407)
}
