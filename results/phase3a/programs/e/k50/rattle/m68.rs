pub fn mix_68(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(85);
    acc = helper_68_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2156);
    acc = helper_68_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2157);
    acc = helper_68_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2158);
    acc = helper_68_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2159);
    acc = helper_68_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2160);
    acc = helper_68_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2161);
    acc = helper_68_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2162);
    acc = helper_68_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2163);
    acc = helper_68_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2164);
    acc = helper_68_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2165);
    acc = helper_68_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2166);
    acc = helper_68_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2167);
    acc = helper_68_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2168);
    acc = helper_68_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2169);
    acc = helper_68_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2170);
    acc = helper_68_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2171);
    acc = helper_68_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2172);
    acc = helper_68_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2173);
    acc = helper_68_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2174);
    acc = helper_68_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2175);
    acc = helper_68_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2176);
    acc = helper_68_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2177);
    acc = helper_68_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2178);
    acc = helper_68_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2179);
    acc = helper_68_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2180);
    acc = helper_68_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2181);
    acc = helper_68_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2182);
    acc = helper_68_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2183);
    acc = helper_68_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2184);
    acc = helper_68_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2185);
    acc = helper_68_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2186);
    acc = helper_68_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2187);
    acc = helper_68_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2188);
    acc = helper_68_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2189);
    acc = helper_68_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2190);
    acc = helper_68_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2191);
    acc
}

pub fn helper_68_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(68);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2108)
}

pub fn helper_68_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(69);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2109)
}

pub fn helper_68_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(70);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2110)
}

pub fn helper_68_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(71);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2111)
}

pub fn helper_68_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(72);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2112)
}

pub fn helper_68_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(73);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2113)
}

pub fn helper_68_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(74);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2114)
}

pub fn helper_68_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(75);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2115)
}

pub fn helper_68_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(76);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2116)
}

pub fn helper_68_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(77);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2117)
}

pub fn helper_68_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(78);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2118)
}

pub fn helper_68_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(79);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2119)
}

pub fn helper_68_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(80);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2120)
}

pub fn helper_68_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(81);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2121)
}

pub fn helper_68_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(82);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2122)
}

pub fn helper_68_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(83);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2123)
}

pub fn helper_68_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(84);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2124)
}

pub fn helper_68_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(85);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2125)
}

pub fn helper_68_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(86);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2126)
}

pub fn helper_68_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(87);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2127)
}

pub fn helper_68_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(88);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2128)
}

pub fn helper_68_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(89);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2129)
}

pub fn helper_68_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(90);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2130)
}

pub fn helper_68_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(91);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2131)
}

pub fn helper_68_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(92);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2132)
}

pub fn helper_68_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(93);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2133)
}

pub fn helper_68_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(94);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2134)
}

pub fn helper_68_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(95);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2135)
}

pub fn helper_68_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(96);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2136)
}

pub fn helper_68_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(97);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2137)
}

pub fn helper_68_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(98);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2138)
}

pub fn helper_68_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(99);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2139)
}

pub fn helper_68_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(100);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2140)
}

pub fn helper_68_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(101);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2141)
}

pub fn helper_68_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(102);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2142)
}

pub fn helper_68_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(103);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2143)
}
