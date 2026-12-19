pub fn mix_63(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(80);
    acc = helper_63_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2071);
    acc = helper_63_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2072);
    acc = helper_63_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2073);
    acc = helper_63_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2074);
    acc = helper_63_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2075);
    acc = helper_63_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2076);
    acc = helper_63_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2077);
    acc = helper_63_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2078);
    acc = helper_63_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2079);
    acc = helper_63_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2080);
    acc = helper_63_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2081);
    acc = helper_63_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2082);
    acc = helper_63_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2083);
    acc = helper_63_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2084);
    acc = helper_63_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2085);
    acc = helper_63_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2086);
    acc = helper_63_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2087);
    acc = helper_63_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2088);
    acc = helper_63_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2089);
    acc = helper_63_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2090);
    acc = helper_63_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2091);
    acc = helper_63_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2092);
    acc = helper_63_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2093);
    acc = helper_63_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2094);
    acc = helper_63_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2095);
    acc = helper_63_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2096);
    acc = helper_63_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2097);
    acc = helper_63_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2098);
    acc = helper_63_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2099);
    acc = helper_63_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2100);
    acc = helper_63_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2101);
    acc = helper_63_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2102);
    acc = helper_63_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2103);
    acc = helper_63_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2104);
    acc = helper_63_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2105);
    acc = helper_63_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2106);
    acc
}

pub fn helper_63_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(63);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1953)
}

pub fn helper_63_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(64);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1954)
}

pub fn helper_63_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(65);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1955)
}

pub fn helper_63_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(66);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1956)
}

pub fn helper_63_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(67);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1957)
}

pub fn helper_63_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(68);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1958)
}

pub fn helper_63_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(69);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1959)
}

pub fn helper_63_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(70);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1960)
}

pub fn helper_63_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(71);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1961)
}

pub fn helper_63_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(72);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1962)
}

pub fn helper_63_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(73);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1963)
}

pub fn helper_63_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(74);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1964)
}

pub fn helper_63_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(75);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1965)
}

pub fn helper_63_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(76);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1966)
}

pub fn helper_63_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(77);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1967)
}

pub fn helper_63_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(78);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1968)
}

pub fn helper_63_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(79);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1969)
}

pub fn helper_63_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(80);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1970)
}

pub fn helper_63_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(81);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1971)
}

pub fn helper_63_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(82);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1972)
}

pub fn helper_63_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(83);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1973)
}

pub fn helper_63_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(84);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1974)
}

pub fn helper_63_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(85);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1975)
}

pub fn helper_63_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(86);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1976)
}

pub fn helper_63_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(87);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1977)
}

pub fn helper_63_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(88);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1978)
}

pub fn helper_63_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(89);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1979)
}

pub fn helper_63_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(90);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1980)
}

pub fn helper_63_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(91);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1981)
}

pub fn helper_63_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(92);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1982)
}

pub fn helper_63_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(93);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1983)
}

pub fn helper_63_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(94);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1984)
}

pub fn helper_63_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(95);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1985)
}

pub fn helper_63_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(96);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1986)
}

pub fn helper_63_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(97);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1987)
}

pub fn helper_63_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(98);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1988)
}
