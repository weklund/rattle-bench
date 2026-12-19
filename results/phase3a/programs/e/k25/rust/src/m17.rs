pub fn mix_17(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(34);
    acc = helper_17_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1289);
    acc = helper_17_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1290);
    acc = helper_17_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1291);
    acc = helper_17_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1292);
    acc = helper_17_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1293);
    acc = helper_17_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1294);
    acc = helper_17_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1295);
    acc = helper_17_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1296);
    acc = helper_17_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1297);
    acc = helper_17_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1298);
    acc = helper_17_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1299);
    acc = helper_17_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1300);
    acc = helper_17_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1301);
    acc = helper_17_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1302);
    acc = helper_17_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1303);
    acc = helper_17_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1304);
    acc = helper_17_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1305);
    acc = helper_17_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1306);
    acc = helper_17_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1307);
    acc = helper_17_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1308);
    acc = helper_17_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1309);
    acc = helper_17_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1310);
    acc = helper_17_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1311);
    acc = helper_17_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1312);
    acc = helper_17_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1313);
    acc = helper_17_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1314);
    acc = helper_17_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1315);
    acc = helper_17_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1316);
    acc = helper_17_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1317);
    acc = helper_17_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1318);
    acc = helper_17_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1319);
    acc = helper_17_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1320);
    acc = helper_17_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1321);
    acc = helper_17_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1322);
    acc = helper_17_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1323);
    acc = helper_17_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1324);
    acc
}

pub fn helper_17_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(17);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 527)
}

pub fn helper_17_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(18);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 528)
}

pub fn helper_17_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(19);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 529)
}

pub fn helper_17_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(20);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 530)
}

pub fn helper_17_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(21);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 531)
}

pub fn helper_17_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(22);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 532)
}

pub fn helper_17_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(23);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 533)
}

pub fn helper_17_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(24);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 534)
}

pub fn helper_17_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(25);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 535)
}

pub fn helper_17_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(26);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 536)
}

pub fn helper_17_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(27);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 537)
}

pub fn helper_17_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(28);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 538)
}

pub fn helper_17_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(29);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 539)
}

pub fn helper_17_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(30);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 540)
}

pub fn helper_17_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(31);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 541)
}

pub fn helper_17_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(32);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 542)
}

pub fn helper_17_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(33);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 543)
}

pub fn helper_17_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(34);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 544)
}

pub fn helper_17_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(35);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 545)
}

pub fn helper_17_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(36);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 546)
}

pub fn helper_17_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(37);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 547)
}

pub fn helper_17_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(38);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 548)
}

pub fn helper_17_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(39);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 549)
}

pub fn helper_17_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(40);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 550)
}

pub fn helper_17_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(41);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 551)
}

pub fn helper_17_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(42);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 552)
}

pub fn helper_17_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(43);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 553)
}

pub fn helper_17_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(44);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 554)
}

pub fn helper_17_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(45);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 555)
}

pub fn helper_17_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(46);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 556)
}

pub fn helper_17_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(47);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 557)
}

pub fn helper_17_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(48);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 558)
}

pub fn helper_17_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(49);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 559)
}

pub fn helper_17_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(50);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 560)
}

pub fn helper_17_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(51);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 561)
}

pub fn helper_17_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(52);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 562)
}
