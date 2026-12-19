pub fn mix_61(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(78);
    acc = helper_61_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2037);
    acc = helper_61_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2038);
    acc = helper_61_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2039);
    acc = helper_61_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2040);
    acc = helper_61_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2041);
    acc = helper_61_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2042);
    acc = helper_61_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2043);
    acc = helper_61_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2044);
    acc = helper_61_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2045);
    acc = helper_61_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2046);
    acc = helper_61_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2047);
    acc = helper_61_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2048);
    acc = helper_61_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2049);
    acc = helper_61_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2050);
    acc = helper_61_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2051);
    acc = helper_61_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2052);
    acc = helper_61_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2053);
    acc = helper_61_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2054);
    acc = helper_61_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2055);
    acc = helper_61_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2056);
    acc = helper_61_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2057);
    acc = helper_61_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2058);
    acc = helper_61_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2059);
    acc = helper_61_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2060);
    acc = helper_61_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2061);
    acc = helper_61_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2062);
    acc = helper_61_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2063);
    acc = helper_61_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2064);
    acc = helper_61_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2065);
    acc = helper_61_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2066);
    acc = helper_61_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2067);
    acc = helper_61_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2068);
    acc = helper_61_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2069);
    acc = helper_61_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2070);
    acc = helper_61_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2071);
    acc = helper_61_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2072);
    acc
}

pub fn helper_61_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(61);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1891)
}

pub fn helper_61_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(62);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1892)
}

pub fn helper_61_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(63);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1893)
}

pub fn helper_61_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(64);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1894)
}

pub fn helper_61_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(65);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1895)
}

pub fn helper_61_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(66);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1896)
}

pub fn helper_61_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(67);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1897)
}

pub fn helper_61_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(68);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1898)
}

pub fn helper_61_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(69);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1899)
}

pub fn helper_61_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(70);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1900)
}

pub fn helper_61_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(71);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1901)
}

pub fn helper_61_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(72);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1902)
}

pub fn helper_61_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(73);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1903)
}

pub fn helper_61_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(74);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1904)
}

pub fn helper_61_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(75);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1905)
}

pub fn helper_61_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(76);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1906)
}

pub fn helper_61_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(77);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1907)
}

pub fn helper_61_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(78);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1908)
}

pub fn helper_61_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(79);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1909)
}

pub fn helper_61_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(80);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1910)
}

pub fn helper_61_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(81);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1911)
}

pub fn helper_61_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(82);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1912)
}

pub fn helper_61_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(83);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1913)
}

pub fn helper_61_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(84);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1914)
}

pub fn helper_61_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(85);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1915)
}

pub fn helper_61_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(86);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1916)
}

pub fn helper_61_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(87);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1917)
}

pub fn helper_61_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(88);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1918)
}

pub fn helper_61_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(89);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1919)
}

pub fn helper_61_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(90);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1920)
}

pub fn helper_61_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(91);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1921)
}

pub fn helper_61_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(92);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1922)
}

pub fn helper_61_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(93);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1923)
}

pub fn helper_61_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(94);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1924)
}

pub fn helper_61_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(95);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1925)
}

pub fn helper_61_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(96);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1926)
}
