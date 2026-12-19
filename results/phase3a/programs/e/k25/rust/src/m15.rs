pub fn mix_15(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(32);
    acc = helper_15_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1255);
    acc = helper_15_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1256);
    acc = helper_15_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1257);
    acc = helper_15_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1258);
    acc = helper_15_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1259);
    acc = helper_15_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1260);
    acc = helper_15_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1261);
    acc = helper_15_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1262);
    acc = helper_15_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1263);
    acc = helper_15_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1264);
    acc = helper_15_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1265);
    acc = helper_15_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1266);
    acc = helper_15_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1267);
    acc = helper_15_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1268);
    acc = helper_15_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1269);
    acc = helper_15_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1270);
    acc = helper_15_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1271);
    acc = helper_15_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1272);
    acc = helper_15_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1273);
    acc = helper_15_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1274);
    acc = helper_15_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1275);
    acc = helper_15_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1276);
    acc = helper_15_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1277);
    acc = helper_15_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1278);
    acc = helper_15_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1279);
    acc = helper_15_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1280);
    acc = helper_15_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1281);
    acc = helper_15_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1282);
    acc = helper_15_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1283);
    acc = helper_15_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1284);
    acc = helper_15_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1285);
    acc = helper_15_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1286);
    acc = helper_15_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1287);
    acc = helper_15_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1288);
    acc = helper_15_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1289);
    acc = helper_15_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1290);
    acc
}

pub fn helper_15_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(15);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 465)
}

pub fn helper_15_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(16);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 466)
}

pub fn helper_15_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(17);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 467)
}

pub fn helper_15_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(18);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 468)
}

pub fn helper_15_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(19);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 469)
}

pub fn helper_15_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(20);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 470)
}

pub fn helper_15_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(21);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 471)
}

pub fn helper_15_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(22);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 472)
}

pub fn helper_15_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(23);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 473)
}

pub fn helper_15_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(24);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 474)
}

pub fn helper_15_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(25);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 475)
}

pub fn helper_15_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(26);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 476)
}

pub fn helper_15_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(27);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 477)
}

pub fn helper_15_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(28);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 478)
}

pub fn helper_15_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(29);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 479)
}

pub fn helper_15_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(30);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 480)
}

pub fn helper_15_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(31);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 481)
}

pub fn helper_15_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(32);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 482)
}

pub fn helper_15_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(33);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 483)
}

pub fn helper_15_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(34);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 484)
}

pub fn helper_15_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(35);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 485)
}

pub fn helper_15_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(36);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 486)
}

pub fn helper_15_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(37);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 487)
}

pub fn helper_15_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(38);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 488)
}

pub fn helper_15_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(39);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 489)
}

pub fn helper_15_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(40);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 490)
}

pub fn helper_15_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(41);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 491)
}

pub fn helper_15_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(42);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 492)
}

pub fn helper_15_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(43);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 493)
}

pub fn helper_15_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(44);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 494)
}

pub fn helper_15_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(45);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 495)
}

pub fn helper_15_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(46);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 496)
}

pub fn helper_15_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(47);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 497)
}

pub fn helper_15_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(48);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 498)
}

pub fn helper_15_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(49);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 499)
}

pub fn helper_15_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(50);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 500)
}
