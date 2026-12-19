pub fn mix_24(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(41);
    acc = helper_24_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1408);
    acc = helper_24_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1409);
    acc = helper_24_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1410);
    acc = helper_24_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1411);
    acc = helper_24_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1412);
    acc = helper_24_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1413);
    acc = helper_24_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1414);
    acc = helper_24_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1415);
    acc = helper_24_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1416);
    acc = helper_24_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1417);
    acc = helper_24_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1418);
    acc = helper_24_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1419);
    acc = helper_24_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1420);
    acc = helper_24_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1421);
    acc = helper_24_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1422);
    acc = helper_24_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1423);
    acc = helper_24_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1424);
    acc = helper_24_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1425);
    acc = helper_24_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1426);
    acc = helper_24_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1427);
    acc = helper_24_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1428);
    acc = helper_24_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1429);
    acc = helper_24_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1430);
    acc = helper_24_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1431);
    acc = helper_24_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1432);
    acc = helper_24_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1433);
    acc = helper_24_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1434);
    acc = helper_24_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1435);
    acc = helper_24_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1436);
    acc = helper_24_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1437);
    acc = helper_24_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1438);
    acc = helper_24_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1439);
    acc = helper_24_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1440);
    acc = helper_24_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1441);
    acc = helper_24_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1442);
    acc = helper_24_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1443);
    acc
}

pub fn helper_24_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(24);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 744)
}

pub fn helper_24_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(25);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 745)
}

pub fn helper_24_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(26);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 746)
}

pub fn helper_24_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(27);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 747)
}

pub fn helper_24_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(28);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 748)
}

pub fn helper_24_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(29);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 749)
}

pub fn helper_24_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(30);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 750)
}

pub fn helper_24_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(31);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 751)
}

pub fn helper_24_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(32);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 752)
}

pub fn helper_24_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(33);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 753)
}

pub fn helper_24_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(34);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 754)
}

pub fn helper_24_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(35);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 755)
}

pub fn helper_24_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(36);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 756)
}

pub fn helper_24_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(37);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 757)
}

pub fn helper_24_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(38);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 758)
}

pub fn helper_24_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(39);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 759)
}

pub fn helper_24_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(40);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 760)
}

pub fn helper_24_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(41);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 761)
}

pub fn helper_24_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(42);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 762)
}

pub fn helper_24_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(43);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 763)
}

pub fn helper_24_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(44);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 764)
}

pub fn helper_24_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(45);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 765)
}

pub fn helper_24_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(46);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 766)
}

pub fn helper_24_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(47);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 767)
}

pub fn helper_24_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(48);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 768)
}

pub fn helper_24_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(49);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 769)
}

pub fn helper_24_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(50);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 770)
}

pub fn helper_24_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(51);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 771)
}

pub fn helper_24_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(52);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 772)
}

pub fn helper_24_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(53);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 773)
}

pub fn helper_24_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(54);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 774)
}

pub fn helper_24_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(55);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 775)
}

pub fn helper_24_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(56);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 776)
}

pub fn helper_24_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(57);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 777)
}

pub fn helper_24_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(58);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 778)
}

pub fn helper_24_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(59);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 779)
}
