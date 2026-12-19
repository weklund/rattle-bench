pub fn mix_56(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(73);
    acc = helper_56_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1952);
    acc = helper_56_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1953);
    acc = helper_56_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1954);
    acc = helper_56_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1955);
    acc = helper_56_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1956);
    acc = helper_56_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1957);
    acc = helper_56_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1958);
    acc = helper_56_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1959);
    acc = helper_56_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1960);
    acc = helper_56_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1961);
    acc = helper_56_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1962);
    acc = helper_56_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1963);
    acc = helper_56_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1964);
    acc = helper_56_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1965);
    acc = helper_56_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1966);
    acc = helper_56_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1967);
    acc = helper_56_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1968);
    acc = helper_56_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1969);
    acc = helper_56_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1970);
    acc = helper_56_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1971);
    acc = helper_56_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1972);
    acc = helper_56_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1973);
    acc = helper_56_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1974);
    acc = helper_56_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1975);
    acc = helper_56_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1976);
    acc = helper_56_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1977);
    acc = helper_56_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1978);
    acc = helper_56_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1979);
    acc = helper_56_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1980);
    acc = helper_56_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1981);
    acc = helper_56_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1982);
    acc = helper_56_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1983);
    acc = helper_56_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1984);
    acc = helper_56_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1985);
    acc = helper_56_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1986);
    acc = helper_56_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1987);
    acc
}

pub fn helper_56_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(56);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1736)
}

pub fn helper_56_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(57);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1737)
}

pub fn helper_56_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(58);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1738)
}

pub fn helper_56_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(59);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1739)
}

pub fn helper_56_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(60);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1740)
}

pub fn helper_56_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(61);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1741)
}

pub fn helper_56_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(62);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1742)
}

pub fn helper_56_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(63);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1743)
}

pub fn helper_56_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(64);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1744)
}

pub fn helper_56_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(65);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1745)
}

pub fn helper_56_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(66);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1746)
}

pub fn helper_56_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(67);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1747)
}

pub fn helper_56_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(68);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1748)
}

pub fn helper_56_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(69);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1749)
}

pub fn helper_56_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(70);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1750)
}

pub fn helper_56_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(71);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1751)
}

pub fn helper_56_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(72);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1752)
}

pub fn helper_56_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(73);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1753)
}

pub fn helper_56_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(74);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1754)
}

pub fn helper_56_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(75);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1755)
}

pub fn helper_56_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(76);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1756)
}

pub fn helper_56_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(77);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1757)
}

pub fn helper_56_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(78);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1758)
}

pub fn helper_56_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(79);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1759)
}

pub fn helper_56_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(80);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1760)
}

pub fn helper_56_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(81);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1761)
}

pub fn helper_56_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(82);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1762)
}

pub fn helper_56_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(83);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1763)
}

pub fn helper_56_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(84);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1764)
}

pub fn helper_56_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(85);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1765)
}

pub fn helper_56_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(86);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1766)
}

pub fn helper_56_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(87);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1767)
}

pub fn helper_56_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(88);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1768)
}

pub fn helper_56_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(89);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1769)
}

pub fn helper_56_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(90);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1770)
}

pub fn helper_56_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(91);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1771)
}
