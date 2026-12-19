pub fn mix_48(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(65);
    acc = helper_48_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1816);
    acc = helper_48_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1817);
    acc = helper_48_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1818);
    acc = helper_48_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1819);
    acc = helper_48_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1820);
    acc = helper_48_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1821);
    acc = helper_48_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1822);
    acc = helper_48_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1823);
    acc = helper_48_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1824);
    acc = helper_48_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1825);
    acc = helper_48_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1826);
    acc = helper_48_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1827);
    acc = helper_48_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1828);
    acc = helper_48_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1829);
    acc = helper_48_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1830);
    acc = helper_48_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1831);
    acc = helper_48_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1832);
    acc = helper_48_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1833);
    acc = helper_48_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1834);
    acc = helper_48_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1835);
    acc = helper_48_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1836);
    acc = helper_48_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1837);
    acc = helper_48_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1838);
    acc = helper_48_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1839);
    acc = helper_48_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1840);
    acc = helper_48_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1841);
    acc = helper_48_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1842);
    acc = helper_48_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1843);
    acc = helper_48_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1844);
    acc = helper_48_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1845);
    acc = helper_48_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1846);
    acc = helper_48_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1847);
    acc = helper_48_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1848);
    acc = helper_48_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1849);
    acc = helper_48_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1850);
    acc = helper_48_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1851);
    acc
}

pub fn helper_48_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(48);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1488)
}

pub fn helper_48_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(49);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1489)
}

pub fn helper_48_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(50);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1490)
}

pub fn helper_48_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(51);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1491)
}

pub fn helper_48_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(52);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1492)
}

pub fn helper_48_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(53);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1493)
}

pub fn helper_48_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(54);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1494)
}

pub fn helper_48_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(55);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1495)
}

pub fn helper_48_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(56);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1496)
}

pub fn helper_48_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(57);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1497)
}

pub fn helper_48_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(58);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1498)
}

pub fn helper_48_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(59);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1499)
}

pub fn helper_48_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(60);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1500)
}

pub fn helper_48_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(61);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1501)
}

pub fn helper_48_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(62);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1502)
}

pub fn helper_48_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(63);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1503)
}

pub fn helper_48_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(64);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1504)
}

pub fn helper_48_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(65);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1505)
}

pub fn helper_48_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(66);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1506)
}

pub fn helper_48_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(67);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1507)
}

pub fn helper_48_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(68);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1508)
}

pub fn helper_48_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(69);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1509)
}

pub fn helper_48_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(70);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1510)
}

pub fn helper_48_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(71);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1511)
}

pub fn helper_48_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(72);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1512)
}

pub fn helper_48_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(73);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1513)
}

pub fn helper_48_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(74);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1514)
}

pub fn helper_48_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(75);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1515)
}

pub fn helper_48_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(76);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1516)
}

pub fn helper_48_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(77);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1517)
}

pub fn helper_48_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(78);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1518)
}

pub fn helper_48_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(79);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1519)
}

pub fn helper_48_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(80);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1520)
}

pub fn helper_48_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(81);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1521)
}

pub fn helper_48_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(82);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1522)
}

pub fn helper_48_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(83);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1523)
}
