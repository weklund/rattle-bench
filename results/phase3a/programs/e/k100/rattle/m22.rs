pub fn mix_22(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(39);
    acc = helper_22_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1374);
    acc = helper_22_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1375);
    acc = helper_22_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1376);
    acc = helper_22_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1377);
    acc = helper_22_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1378);
    acc = helper_22_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1379);
    acc = helper_22_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1380);
    acc = helper_22_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1381);
    acc = helper_22_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1382);
    acc = helper_22_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1383);
    acc = helper_22_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1384);
    acc = helper_22_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1385);
    acc = helper_22_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1386);
    acc = helper_22_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1387);
    acc = helper_22_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1388);
    acc = helper_22_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1389);
    acc = helper_22_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1390);
    acc = helper_22_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1391);
    acc = helper_22_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1392);
    acc = helper_22_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1393);
    acc = helper_22_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1394);
    acc = helper_22_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1395);
    acc = helper_22_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1396);
    acc = helper_22_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1397);
    acc = helper_22_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1398);
    acc = helper_22_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1399);
    acc = helper_22_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1400);
    acc = helper_22_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1401);
    acc = helper_22_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1402);
    acc = helper_22_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1403);
    acc = helper_22_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1404);
    acc = helper_22_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1405);
    acc = helper_22_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1406);
    acc = helper_22_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1407);
    acc = helper_22_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1408);
    acc = helper_22_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1409);
    acc
}

pub fn helper_22_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(22);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 682)
}

pub fn helper_22_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(23);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 683)
}

pub fn helper_22_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(24);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 684)
}

pub fn helper_22_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(25);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 685)
}

pub fn helper_22_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(26);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 686)
}

pub fn helper_22_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(27);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 687)
}

pub fn helper_22_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(28);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 688)
}

pub fn helper_22_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(29);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 689)
}

pub fn helper_22_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(30);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 690)
}

pub fn helper_22_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(31);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 691)
}

pub fn helper_22_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(32);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 692)
}

pub fn helper_22_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(33);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 693)
}

pub fn helper_22_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(34);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 694)
}

pub fn helper_22_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(35);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 695)
}

pub fn helper_22_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(36);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 696)
}

pub fn helper_22_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(37);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 697)
}

pub fn helper_22_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(38);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 698)
}

pub fn helper_22_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(39);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 699)
}

pub fn helper_22_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(40);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 700)
}

pub fn helper_22_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(41);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 701)
}

pub fn helper_22_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(42);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 702)
}

pub fn helper_22_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(43);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 703)
}

pub fn helper_22_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(44);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 704)
}

pub fn helper_22_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(45);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 705)
}

pub fn helper_22_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(46);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 706)
}

pub fn helper_22_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(47);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 707)
}

pub fn helper_22_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(48);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 708)
}

pub fn helper_22_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(49);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 709)
}

pub fn helper_22_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(50);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 710)
}

pub fn helper_22_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(51);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 711)
}

pub fn helper_22_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(52);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 712)
}

pub fn helper_22_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(53);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 713)
}

pub fn helper_22_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(54);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 714)
}

pub fn helper_22_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(55);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 715)
}

pub fn helper_22_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(56);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 716)
}

pub fn helper_22_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(57);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 717)
}
