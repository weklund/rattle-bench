pub fn mix_23(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(40);
    acc = helper_23_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1391);
    acc = helper_23_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1392);
    acc = helper_23_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1393);
    acc = helper_23_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1394);
    acc = helper_23_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1395);
    acc = helper_23_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1396);
    acc = helper_23_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1397);
    acc = helper_23_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1398);
    acc = helper_23_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1399);
    acc = helper_23_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1400);
    acc = helper_23_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1401);
    acc = helper_23_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1402);
    acc = helper_23_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1403);
    acc = helper_23_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1404);
    acc = helper_23_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1405);
    acc = helper_23_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1406);
    acc = helper_23_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1407);
    acc = helper_23_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1408);
    acc = helper_23_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1409);
    acc = helper_23_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1410);
    acc = helper_23_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1411);
    acc = helper_23_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1412);
    acc = helper_23_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1413);
    acc = helper_23_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1414);
    acc = helper_23_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1415);
    acc = helper_23_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1416);
    acc = helper_23_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1417);
    acc = helper_23_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1418);
    acc = helper_23_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1419);
    acc = helper_23_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1420);
    acc = helper_23_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1421);
    acc = helper_23_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1422);
    acc = helper_23_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1423);
    acc = helper_23_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1424);
    acc = helper_23_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1425);
    acc = helper_23_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1426);
    acc
}

pub fn helper_23_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(23);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 713)
}

pub fn helper_23_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(24);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 714)
}

pub fn helper_23_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(25);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 715)
}

pub fn helper_23_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(26);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 716)
}

pub fn helper_23_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(27);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 717)
}

pub fn helper_23_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(28);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 718)
}

pub fn helper_23_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(29);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 719)
}

pub fn helper_23_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(30);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 720)
}

pub fn helper_23_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(31);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 721)
}

pub fn helper_23_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(32);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 722)
}

pub fn helper_23_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(33);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 723)
}

pub fn helper_23_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(34);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 724)
}

pub fn helper_23_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(35);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 725)
}

pub fn helper_23_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(36);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 726)
}

pub fn helper_23_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(37);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 727)
}

pub fn helper_23_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(38);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 728)
}

pub fn helper_23_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(39);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 729)
}

pub fn helper_23_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(40);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 730)
}

pub fn helper_23_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(41);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 731)
}

pub fn helper_23_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(42);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 732)
}

pub fn helper_23_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(43);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 733)
}

pub fn helper_23_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(44);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 734)
}

pub fn helper_23_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(45);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 735)
}

pub fn helper_23_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(46);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 736)
}

pub fn helper_23_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(47);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 737)
}

pub fn helper_23_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(48);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 738)
}

pub fn helper_23_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(49);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 739)
}

pub fn helper_23_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(50);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 740)
}

pub fn helper_23_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(51);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 741)
}

pub fn helper_23_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(52);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 742)
}

pub fn helper_23_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(53);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 743)
}

pub fn helper_23_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(54);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 744)
}

pub fn helper_23_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(55);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 745)
}

pub fn helper_23_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(56);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 746)
}

pub fn helper_23_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(57);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 747)
}

pub fn helper_23_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(58);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 748)
}
