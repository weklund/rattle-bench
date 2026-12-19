pub fn mix_53(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(70);
    acc = helper_53_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1901);
    acc = helper_53_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1902);
    acc = helper_53_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1903);
    acc = helper_53_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1904);
    acc = helper_53_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1905);
    acc = helper_53_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1906);
    acc = helper_53_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1907);
    acc = helper_53_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1908);
    acc = helper_53_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1909);
    acc = helper_53_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1910);
    acc = helper_53_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1911);
    acc = helper_53_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1912);
    acc = helper_53_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1913);
    acc = helper_53_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1914);
    acc = helper_53_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1915);
    acc = helper_53_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1916);
    acc = helper_53_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1917);
    acc = helper_53_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1918);
    acc = helper_53_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1919);
    acc = helper_53_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1920);
    acc = helper_53_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1921);
    acc = helper_53_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1922);
    acc = helper_53_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1923);
    acc = helper_53_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1924);
    acc = helper_53_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1925);
    acc = helper_53_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1926);
    acc = helper_53_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1927);
    acc = helper_53_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1928);
    acc = helper_53_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1929);
    acc = helper_53_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1930);
    acc = helper_53_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1931);
    acc = helper_53_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1932);
    acc = helper_53_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1933);
    acc = helper_53_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1934);
    acc = helper_53_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1935);
    acc = helper_53_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1936);
    acc
}

pub fn helper_53_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(53);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1643)
}

pub fn helper_53_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(54);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1644)
}

pub fn helper_53_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(55);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1645)
}

pub fn helper_53_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(56);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1646)
}

pub fn helper_53_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(57);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1647)
}

pub fn helper_53_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(58);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1648)
}

pub fn helper_53_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(59);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1649)
}

pub fn helper_53_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(60);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1650)
}

pub fn helper_53_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(61);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1651)
}

pub fn helper_53_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(62);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1652)
}

pub fn helper_53_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(63);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1653)
}

pub fn helper_53_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(64);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1654)
}

pub fn helper_53_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(65);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1655)
}

pub fn helper_53_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(66);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1656)
}

pub fn helper_53_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(67);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1657)
}

pub fn helper_53_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(68);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1658)
}

pub fn helper_53_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(69);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1659)
}

pub fn helper_53_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(70);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1660)
}

pub fn helper_53_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(71);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1661)
}

pub fn helper_53_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(72);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1662)
}

pub fn helper_53_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(73);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1663)
}

pub fn helper_53_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(74);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1664)
}

pub fn helper_53_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(75);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1665)
}

pub fn helper_53_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(76);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1666)
}

pub fn helper_53_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(77);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1667)
}

pub fn helper_53_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(78);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1668)
}

pub fn helper_53_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(79);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1669)
}

pub fn helper_53_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(80);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1670)
}

pub fn helper_53_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(81);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1671)
}

pub fn helper_53_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(82);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1672)
}

pub fn helper_53_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(83);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1673)
}

pub fn helper_53_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(84);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1674)
}

pub fn helper_53_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(85);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1675)
}

pub fn helper_53_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(86);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1676)
}

pub fn helper_53_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(87);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1677)
}

pub fn helper_53_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(88);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1678)
}
