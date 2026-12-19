pub fn mix_20(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(37);
    acc = helper_20_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1340);
    acc = helper_20_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1341);
    acc = helper_20_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1342);
    acc = helper_20_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1343);
    acc = helper_20_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1344);
    acc = helper_20_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1345);
    acc = helper_20_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1346);
    acc = helper_20_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1347);
    acc = helper_20_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1348);
    acc = helper_20_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1349);
    acc = helper_20_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1350);
    acc = helper_20_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1351);
    acc = helper_20_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1352);
    acc = helper_20_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1353);
    acc = helper_20_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1354);
    acc = helper_20_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1355);
    acc = helper_20_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1356);
    acc = helper_20_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1357);
    acc = helper_20_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1358);
    acc = helper_20_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1359);
    acc = helper_20_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1360);
    acc = helper_20_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1361);
    acc = helper_20_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1362);
    acc = helper_20_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1363);
    acc = helper_20_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1364);
    acc = helper_20_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1365);
    acc = helper_20_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1366);
    acc = helper_20_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1367);
    acc = helper_20_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1368);
    acc = helper_20_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1369);
    acc = helper_20_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1370);
    acc = helper_20_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1371);
    acc = helper_20_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1372);
    acc = helper_20_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1373);
    acc = helper_20_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1374);
    acc = helper_20_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1375);
    acc
}

pub fn helper_20_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(20);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 620)
}

pub fn helper_20_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(21);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 621)
}

pub fn helper_20_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(22);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 622)
}

pub fn helper_20_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(23);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 623)
}

pub fn helper_20_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(24);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 624)
}

pub fn helper_20_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(25);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 625)
}

pub fn helper_20_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(26);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 626)
}

pub fn helper_20_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(27);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 627)
}

pub fn helper_20_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(28);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 628)
}

pub fn helper_20_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(29);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 629)
}

pub fn helper_20_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(30);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 630)
}

pub fn helper_20_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(31);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 631)
}

pub fn helper_20_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(32);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 632)
}

pub fn helper_20_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(33);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 633)
}

pub fn helper_20_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(34);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 634)
}

pub fn helper_20_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(35);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 635)
}

pub fn helper_20_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(36);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 636)
}

pub fn helper_20_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(37);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 637)
}

pub fn helper_20_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(38);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 638)
}

pub fn helper_20_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(39);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 639)
}

pub fn helper_20_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(40);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 640)
}

pub fn helper_20_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(41);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 641)
}

pub fn helper_20_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(42);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 642)
}

pub fn helper_20_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(43);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 643)
}

pub fn helper_20_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(44);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 644)
}

pub fn helper_20_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(45);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 645)
}

pub fn helper_20_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(46);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 646)
}

pub fn helper_20_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(47);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 647)
}

pub fn helper_20_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(48);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 648)
}

pub fn helper_20_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(49);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 649)
}

pub fn helper_20_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(50);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 650)
}

pub fn helper_20_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(51);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 651)
}

pub fn helper_20_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(52);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 652)
}

pub fn helper_20_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(53);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 653)
}

pub fn helper_20_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(54);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 654)
}

pub fn helper_20_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(55);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 655)
}
