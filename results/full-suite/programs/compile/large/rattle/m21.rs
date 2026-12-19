pub fn mix_21(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(38);
    acc = helper_21_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1357);
    acc = helper_21_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1358);
    acc = helper_21_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1359);
    acc = helper_21_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1360);
    acc = helper_21_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1361);
    acc = helper_21_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1362);
    acc = helper_21_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1363);
    acc = helper_21_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1364);
    acc = helper_21_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1365);
    acc = helper_21_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1366);
    acc = helper_21_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1367);
    acc = helper_21_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1368);
    acc = helper_21_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1369);
    acc = helper_21_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1370);
    acc = helper_21_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1371);
    acc = helper_21_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1372);
    acc = helper_21_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1373);
    acc = helper_21_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1374);
    acc = helper_21_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1375);
    acc = helper_21_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1376);
    acc = helper_21_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1377);
    acc = helper_21_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1378);
    acc = helper_21_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1379);
    acc = helper_21_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1380);
    acc = helper_21_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1381);
    acc = helper_21_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1382);
    acc = helper_21_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1383);
    acc = helper_21_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1384);
    acc = helper_21_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1385);
    acc = helper_21_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1386);
    acc = helper_21_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1387);
    acc = helper_21_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1388);
    acc = helper_21_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1389);
    acc = helper_21_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1390);
    acc = helper_21_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1391);
    acc = helper_21_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1392);
    acc
}

pub fn helper_21_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(21);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 651)
}

pub fn helper_21_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(22);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 652)
}

pub fn helper_21_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(23);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 653)
}

pub fn helper_21_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(24);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 654)
}

pub fn helper_21_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(25);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 655)
}

pub fn helper_21_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(26);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 656)
}

pub fn helper_21_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(27);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 657)
}

pub fn helper_21_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(28);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 658)
}

pub fn helper_21_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(29);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 659)
}

pub fn helper_21_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(30);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 660)
}

pub fn helper_21_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(31);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 661)
}

pub fn helper_21_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(32);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 662)
}

pub fn helper_21_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(33);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 663)
}

pub fn helper_21_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(34);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 664)
}

pub fn helper_21_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(35);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 665)
}

pub fn helper_21_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(36);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 666)
}

pub fn helper_21_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(37);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 667)
}

pub fn helper_21_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(38);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 668)
}

pub fn helper_21_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(39);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 669)
}

pub fn helper_21_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(40);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 670)
}

pub fn helper_21_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(41);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 671)
}

pub fn helper_21_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(42);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 672)
}

pub fn helper_21_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(43);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 673)
}

pub fn helper_21_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(44);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 674)
}

pub fn helper_21_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(45);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 675)
}

pub fn helper_21_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(46);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 676)
}

pub fn helper_21_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(47);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 677)
}

pub fn helper_21_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(48);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 678)
}

pub fn helper_21_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(49);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 679)
}

pub fn helper_21_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(50);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 680)
}

pub fn helper_21_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(51);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 681)
}

pub fn helper_21_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(52);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 682)
}

pub fn helper_21_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(53);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 683)
}

pub fn helper_21_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(54);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 684)
}

pub fn helper_21_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(55);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 685)
}

pub fn helper_21_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(56);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 686)
}
