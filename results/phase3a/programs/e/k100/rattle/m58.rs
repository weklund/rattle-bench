pub fn mix_58(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(75);
    acc = helper_58_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1986);
    acc = helper_58_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1987);
    acc = helper_58_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1988);
    acc = helper_58_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1989);
    acc = helper_58_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1990);
    acc = helper_58_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1991);
    acc = helper_58_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1992);
    acc = helper_58_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1993);
    acc = helper_58_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1994);
    acc = helper_58_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1995);
    acc = helper_58_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1996);
    acc = helper_58_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1997);
    acc = helper_58_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1998);
    acc = helper_58_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1999);
    acc = helper_58_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2000);
    acc = helper_58_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2001);
    acc = helper_58_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2002);
    acc = helper_58_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2003);
    acc = helper_58_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2004);
    acc = helper_58_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2005);
    acc = helper_58_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2006);
    acc = helper_58_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2007);
    acc = helper_58_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2008);
    acc = helper_58_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2009);
    acc = helper_58_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2010);
    acc = helper_58_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2011);
    acc = helper_58_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2012);
    acc = helper_58_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2013);
    acc = helper_58_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2014);
    acc = helper_58_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2015);
    acc = helper_58_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2016);
    acc = helper_58_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2017);
    acc = helper_58_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2018);
    acc = helper_58_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2019);
    acc = helper_58_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2020);
    acc = helper_58_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2021);
    acc
}

pub fn helper_58_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(58);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1798)
}

pub fn helper_58_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(59);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1799)
}

pub fn helper_58_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(60);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1800)
}

pub fn helper_58_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(61);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1801)
}

pub fn helper_58_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(62);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1802)
}

pub fn helper_58_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(63);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1803)
}

pub fn helper_58_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(64);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1804)
}

pub fn helper_58_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(65);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1805)
}

pub fn helper_58_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(66);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1806)
}

pub fn helper_58_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(67);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1807)
}

pub fn helper_58_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(68);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1808)
}

pub fn helper_58_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(69);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1809)
}

pub fn helper_58_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(70);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1810)
}

pub fn helper_58_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(71);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1811)
}

pub fn helper_58_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(72);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1812)
}

pub fn helper_58_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(73);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1813)
}

pub fn helper_58_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(74);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1814)
}

pub fn helper_58_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(75);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1815)
}

pub fn helper_58_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(76);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1816)
}

pub fn helper_58_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(77);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1817)
}

pub fn helper_58_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(78);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1818)
}

pub fn helper_58_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(79);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1819)
}

pub fn helper_58_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(80);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1820)
}

pub fn helper_58_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(81);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1821)
}

pub fn helper_58_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(82);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1822)
}

pub fn helper_58_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(83);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1823)
}

pub fn helper_58_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(84);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1824)
}

pub fn helper_58_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(85);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1825)
}

pub fn helper_58_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(86);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1826)
}

pub fn helper_58_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(87);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1827)
}

pub fn helper_58_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(88);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1828)
}

pub fn helper_58_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(89);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1829)
}

pub fn helper_58_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(90);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1830)
}

pub fn helper_58_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(91);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1831)
}

pub fn helper_58_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(92);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1832)
}

pub fn helper_58_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(93);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1833)
}
