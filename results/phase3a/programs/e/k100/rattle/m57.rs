pub fn mix_57(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(74);
    acc = helper_57_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1969);
    acc = helper_57_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1970);
    acc = helper_57_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1971);
    acc = helper_57_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1972);
    acc = helper_57_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1973);
    acc = helper_57_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1974);
    acc = helper_57_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1975);
    acc = helper_57_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1976);
    acc = helper_57_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1977);
    acc = helper_57_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1978);
    acc = helper_57_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1979);
    acc = helper_57_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1980);
    acc = helper_57_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1981);
    acc = helper_57_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1982);
    acc = helper_57_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1983);
    acc = helper_57_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1984);
    acc = helper_57_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1985);
    acc = helper_57_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1986);
    acc = helper_57_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1987);
    acc = helper_57_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1988);
    acc = helper_57_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1989);
    acc = helper_57_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1990);
    acc = helper_57_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1991);
    acc = helper_57_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1992);
    acc = helper_57_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1993);
    acc = helper_57_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1994);
    acc = helper_57_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1995);
    acc = helper_57_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1996);
    acc = helper_57_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1997);
    acc = helper_57_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1998);
    acc = helper_57_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1999);
    acc = helper_57_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2000);
    acc = helper_57_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2001);
    acc = helper_57_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2002);
    acc = helper_57_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2003);
    acc = helper_57_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2004);
    acc
}

pub fn helper_57_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(57);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1767)
}

pub fn helper_57_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(58);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1768)
}

pub fn helper_57_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(59);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1769)
}

pub fn helper_57_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(60);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1770)
}

pub fn helper_57_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(61);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1771)
}

pub fn helper_57_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(62);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1772)
}

pub fn helper_57_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(63);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1773)
}

pub fn helper_57_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(64);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1774)
}

pub fn helper_57_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(65);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1775)
}

pub fn helper_57_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(66);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1776)
}

pub fn helper_57_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(67);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1777)
}

pub fn helper_57_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(68);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1778)
}

pub fn helper_57_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(69);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1779)
}

pub fn helper_57_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(70);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1780)
}

pub fn helper_57_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(71);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1781)
}

pub fn helper_57_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(72);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1782)
}

pub fn helper_57_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(73);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1783)
}

pub fn helper_57_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(74);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1784)
}

pub fn helper_57_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(75);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1785)
}

pub fn helper_57_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(76);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1786)
}

pub fn helper_57_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(77);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1787)
}

pub fn helper_57_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(78);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1788)
}

pub fn helper_57_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(79);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1789)
}

pub fn helper_57_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(80);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1790)
}

pub fn helper_57_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(81);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1791)
}

pub fn helper_57_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(82);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1792)
}

pub fn helper_57_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(83);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1793)
}

pub fn helper_57_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(84);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1794)
}

pub fn helper_57_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(85);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1795)
}

pub fn helper_57_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(86);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1796)
}

pub fn helper_57_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(87);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1797)
}

pub fn helper_57_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(88);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1798)
}

pub fn helper_57_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(89);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1799)
}

pub fn helper_57_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(90);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1800)
}

pub fn helper_57_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(91);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1801)
}

pub fn helper_57_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(92);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1802)
}
