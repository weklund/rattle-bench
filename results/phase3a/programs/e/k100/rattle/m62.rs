pub fn mix_62(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(79);
    acc = helper_62_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2054);
    acc = helper_62_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2055);
    acc = helper_62_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2056);
    acc = helper_62_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2057);
    acc = helper_62_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2058);
    acc = helper_62_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2059);
    acc = helper_62_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2060);
    acc = helper_62_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2061);
    acc = helper_62_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2062);
    acc = helper_62_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2063);
    acc = helper_62_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2064);
    acc = helper_62_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2065);
    acc = helper_62_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2066);
    acc = helper_62_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2067);
    acc = helper_62_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2068);
    acc = helper_62_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2069);
    acc = helper_62_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2070);
    acc = helper_62_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2071);
    acc = helper_62_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2072);
    acc = helper_62_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2073);
    acc = helper_62_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2074);
    acc = helper_62_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2075);
    acc = helper_62_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2076);
    acc = helper_62_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2077);
    acc = helper_62_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2078);
    acc = helper_62_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2079);
    acc = helper_62_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2080);
    acc = helper_62_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2081);
    acc = helper_62_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2082);
    acc = helper_62_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2083);
    acc = helper_62_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2084);
    acc = helper_62_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2085);
    acc = helper_62_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2086);
    acc = helper_62_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2087);
    acc = helper_62_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2088);
    acc = helper_62_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2089);
    acc
}

pub fn helper_62_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(62);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1922)
}

pub fn helper_62_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(63);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1923)
}

pub fn helper_62_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(64);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1924)
}

pub fn helper_62_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(65);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1925)
}

pub fn helper_62_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(66);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1926)
}

pub fn helper_62_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(67);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1927)
}

pub fn helper_62_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(68);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1928)
}

pub fn helper_62_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(69);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1929)
}

pub fn helper_62_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(70);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1930)
}

pub fn helper_62_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(71);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1931)
}

pub fn helper_62_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(72);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1932)
}

pub fn helper_62_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(73);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1933)
}

pub fn helper_62_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(74);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1934)
}

pub fn helper_62_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(75);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1935)
}

pub fn helper_62_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(76);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1936)
}

pub fn helper_62_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(77);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1937)
}

pub fn helper_62_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(78);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1938)
}

pub fn helper_62_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(79);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1939)
}

pub fn helper_62_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(80);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1940)
}

pub fn helper_62_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(81);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1941)
}

pub fn helper_62_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(82);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1942)
}

pub fn helper_62_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(83);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1943)
}

pub fn helper_62_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(84);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1944)
}

pub fn helper_62_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(85);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1945)
}

pub fn helper_62_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(86);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1946)
}

pub fn helper_62_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(87);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1947)
}

pub fn helper_62_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(88);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1948)
}

pub fn helper_62_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(89);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1949)
}

pub fn helper_62_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(90);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1950)
}

pub fn helper_62_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(91);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1951)
}

pub fn helper_62_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(92);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1952)
}

pub fn helper_62_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(93);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1953)
}

pub fn helper_62_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(94);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1954)
}

pub fn helper_62_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(95);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1955)
}

pub fn helper_62_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(96);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1956)
}

pub fn helper_62_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(97);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1957)
}
