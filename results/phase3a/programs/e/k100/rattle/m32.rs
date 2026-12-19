pub fn mix_32(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(49);
    acc = helper_32_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1544);
    acc = helper_32_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1545);
    acc = helper_32_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1546);
    acc = helper_32_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1547);
    acc = helper_32_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1548);
    acc = helper_32_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1549);
    acc = helper_32_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1550);
    acc = helper_32_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1551);
    acc = helper_32_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1552);
    acc = helper_32_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1553);
    acc = helper_32_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1554);
    acc = helper_32_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1555);
    acc = helper_32_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1556);
    acc = helper_32_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1557);
    acc = helper_32_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1558);
    acc = helper_32_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1559);
    acc = helper_32_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1560);
    acc = helper_32_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1561);
    acc = helper_32_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1562);
    acc = helper_32_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1563);
    acc = helper_32_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1564);
    acc = helper_32_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1565);
    acc = helper_32_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1566);
    acc = helper_32_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1567);
    acc = helper_32_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1568);
    acc = helper_32_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1569);
    acc = helper_32_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1570);
    acc = helper_32_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1571);
    acc = helper_32_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1572);
    acc = helper_32_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1573);
    acc = helper_32_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1574);
    acc = helper_32_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1575);
    acc = helper_32_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1576);
    acc = helper_32_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1577);
    acc = helper_32_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1578);
    acc = helper_32_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1579);
    acc
}

pub fn helper_32_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(32);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 992)
}

pub fn helper_32_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(33);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 993)
}

pub fn helper_32_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(34);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 994)
}

pub fn helper_32_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(35);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 995)
}

pub fn helper_32_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(36);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 996)
}

pub fn helper_32_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(37);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 997)
}

pub fn helper_32_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(38);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 998)
}

pub fn helper_32_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(39);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 999)
}

pub fn helper_32_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(40);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1000)
}

pub fn helper_32_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(41);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1001)
}

pub fn helper_32_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(42);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1002)
}

pub fn helper_32_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(43);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1003)
}

pub fn helper_32_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(44);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1004)
}

pub fn helper_32_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(45);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1005)
}

pub fn helper_32_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(46);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1006)
}

pub fn helper_32_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(47);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1007)
}

pub fn helper_32_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(48);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1008)
}

pub fn helper_32_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(49);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1009)
}

pub fn helper_32_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(50);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1010)
}

pub fn helper_32_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(51);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1011)
}

pub fn helper_32_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(52);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1012)
}

pub fn helper_32_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(53);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1013)
}

pub fn helper_32_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(54);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1014)
}

pub fn helper_32_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(55);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1015)
}

pub fn helper_32_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(56);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1016)
}

pub fn helper_32_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(57);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1017)
}

pub fn helper_32_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(58);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1018)
}

pub fn helper_32_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(59);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1019)
}

pub fn helper_32_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(60);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1020)
}

pub fn helper_32_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(61);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1021)
}

pub fn helper_32_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(62);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1022)
}

pub fn helper_32_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(63);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1023)
}

pub fn helper_32_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(64);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1024)
}

pub fn helper_32_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(65);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1025)
}

pub fn helper_32_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(66);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1026)
}

pub fn helper_32_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(67);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1027)
}
