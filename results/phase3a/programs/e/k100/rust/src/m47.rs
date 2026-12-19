pub fn mix_47(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(64);
    acc = helper_47_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1799);
    acc = helper_47_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1800);
    acc = helper_47_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1801);
    acc = helper_47_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1802);
    acc = helper_47_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1803);
    acc = helper_47_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1804);
    acc = helper_47_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1805);
    acc = helper_47_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1806);
    acc = helper_47_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1807);
    acc = helper_47_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1808);
    acc = helper_47_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1809);
    acc = helper_47_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1810);
    acc = helper_47_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1811);
    acc = helper_47_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1812);
    acc = helper_47_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1813);
    acc = helper_47_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1814);
    acc = helper_47_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1815);
    acc = helper_47_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1816);
    acc = helper_47_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1817);
    acc = helper_47_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1818);
    acc = helper_47_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1819);
    acc = helper_47_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1820);
    acc = helper_47_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1821);
    acc = helper_47_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1822);
    acc = helper_47_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1823);
    acc = helper_47_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1824);
    acc = helper_47_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1825);
    acc = helper_47_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1826);
    acc = helper_47_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1827);
    acc = helper_47_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1828);
    acc = helper_47_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1829);
    acc = helper_47_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1830);
    acc = helper_47_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1831);
    acc = helper_47_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1832);
    acc = helper_47_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1833);
    acc = helper_47_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1834);
    acc
}

pub fn helper_47_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(47);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1457)
}

pub fn helper_47_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(48);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1458)
}

pub fn helper_47_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(49);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1459)
}

pub fn helper_47_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(50);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1460)
}

pub fn helper_47_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(51);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1461)
}

pub fn helper_47_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(52);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1462)
}

pub fn helper_47_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(53);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1463)
}

pub fn helper_47_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(54);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1464)
}

pub fn helper_47_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(55);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1465)
}

pub fn helper_47_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(56);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1466)
}

pub fn helper_47_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(57);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1467)
}

pub fn helper_47_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(58);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1468)
}

pub fn helper_47_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(59);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1469)
}

pub fn helper_47_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(60);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1470)
}

pub fn helper_47_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(61);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1471)
}

pub fn helper_47_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(62);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1472)
}

pub fn helper_47_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(63);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1473)
}

pub fn helper_47_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(64);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1474)
}

pub fn helper_47_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(65);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1475)
}

pub fn helper_47_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(66);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1476)
}

pub fn helper_47_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(67);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1477)
}

pub fn helper_47_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(68);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1478)
}

pub fn helper_47_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(69);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1479)
}

pub fn helper_47_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(70);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1480)
}

pub fn helper_47_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(71);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1481)
}

pub fn helper_47_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(72);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1482)
}

pub fn helper_47_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(73);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1483)
}

pub fn helper_47_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(74);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1484)
}

pub fn helper_47_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(75);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1485)
}

pub fn helper_47_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(76);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1486)
}

pub fn helper_47_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(77);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1487)
}

pub fn helper_47_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(78);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1488)
}

pub fn helper_47_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(79);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1489)
}

pub fn helper_47_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(80);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1490)
}

pub fn helper_47_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(81);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1491)
}

pub fn helper_47_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(82);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1492)
}
