pub fn mix_16(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(33);
    acc = helper_16_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1272);
    acc = helper_16_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1273);
    acc = helper_16_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1274);
    acc = helper_16_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1275);
    acc = helper_16_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1276);
    acc = helper_16_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1277);
    acc = helper_16_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1278);
    acc = helper_16_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1279);
    acc = helper_16_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1280);
    acc = helper_16_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1281);
    acc = helper_16_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1282);
    acc = helper_16_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1283);
    acc = helper_16_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1284);
    acc = helper_16_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1285);
    acc = helper_16_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1286);
    acc = helper_16_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1287);
    acc = helper_16_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1288);
    acc = helper_16_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1289);
    acc = helper_16_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1290);
    acc = helper_16_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1291);
    acc = helper_16_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1292);
    acc = helper_16_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1293);
    acc = helper_16_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1294);
    acc = helper_16_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1295);
    acc = helper_16_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1296);
    acc = helper_16_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1297);
    acc = helper_16_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1298);
    acc = helper_16_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1299);
    acc = helper_16_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1300);
    acc = helper_16_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1301);
    acc = helper_16_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1302);
    acc = helper_16_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1303);
    acc = helper_16_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1304);
    acc = helper_16_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1305);
    acc = helper_16_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1306);
    acc = helper_16_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1307);
    acc
}

pub fn helper_16_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(16);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 496)
}

pub fn helper_16_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(17);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 497)
}

pub fn helper_16_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(18);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 498)
}

pub fn helper_16_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(19);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 499)
}

pub fn helper_16_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(20);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 500)
}

pub fn helper_16_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(21);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 501)
}

pub fn helper_16_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(22);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 502)
}

pub fn helper_16_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(23);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 503)
}

pub fn helper_16_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(24);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 504)
}

pub fn helper_16_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(25);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 505)
}

pub fn helper_16_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(26);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 506)
}

pub fn helper_16_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(27);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 507)
}

pub fn helper_16_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(28);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 508)
}

pub fn helper_16_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(29);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 509)
}

pub fn helper_16_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(30);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 510)
}

pub fn helper_16_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(31);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 511)
}

pub fn helper_16_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(32);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 512)
}

pub fn helper_16_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(33);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 513)
}

pub fn helper_16_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(34);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 514)
}

pub fn helper_16_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(35);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 515)
}

pub fn helper_16_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(36);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 516)
}

pub fn helper_16_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(37);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 517)
}

pub fn helper_16_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(38);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 518)
}

pub fn helper_16_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(39);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 519)
}

pub fn helper_16_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(40);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 520)
}

pub fn helper_16_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(41);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 521)
}

pub fn helper_16_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(42);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 522)
}

pub fn helper_16_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(43);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 523)
}

pub fn helper_16_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(44);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 524)
}

pub fn helper_16_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(45);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 525)
}

pub fn helper_16_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(46);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 526)
}

pub fn helper_16_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(47);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 527)
}

pub fn helper_16_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(48);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 528)
}

pub fn helper_16_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(49);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 529)
}

pub fn helper_16_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(50);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 530)
}

pub fn helper_16_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(51);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 531)
}
