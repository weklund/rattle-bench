pub fn mix_78(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(95);
    acc = helper_78_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2326);
    acc = helper_78_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2327);
    acc = helper_78_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2328);
    acc = helper_78_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2329);
    acc = helper_78_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2330);
    acc = helper_78_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2331);
    acc = helper_78_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2332);
    acc = helper_78_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2333);
    acc = helper_78_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2334);
    acc = helper_78_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2335);
    acc = helper_78_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2336);
    acc = helper_78_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2337);
    acc = helper_78_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2338);
    acc = helper_78_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2339);
    acc = helper_78_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2340);
    acc = helper_78_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2341);
    acc = helper_78_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2342);
    acc = helper_78_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2343);
    acc = helper_78_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2344);
    acc = helper_78_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2345);
    acc = helper_78_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2346);
    acc = helper_78_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2347);
    acc = helper_78_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2348);
    acc = helper_78_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2349);
    acc = helper_78_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2350);
    acc = helper_78_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2351);
    acc = helper_78_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2352);
    acc = helper_78_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2353);
    acc = helper_78_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2354);
    acc = helper_78_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2355);
    acc = helper_78_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2356);
    acc = helper_78_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2357);
    acc = helper_78_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2358);
    acc = helper_78_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2359);
    acc = helper_78_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2360);
    acc = helper_78_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2361);
    acc
}

pub fn helper_78_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(78);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2418)
}

pub fn helper_78_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(79);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2419)
}

pub fn helper_78_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(80);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2420)
}

pub fn helper_78_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(81);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2421)
}

pub fn helper_78_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(82);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2422)
}

pub fn helper_78_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(83);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2423)
}

pub fn helper_78_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(84);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2424)
}

pub fn helper_78_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(85);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2425)
}

pub fn helper_78_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(86);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2426)
}

pub fn helper_78_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(87);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2427)
}

pub fn helper_78_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(88);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2428)
}

pub fn helper_78_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(89);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2429)
}

pub fn helper_78_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(90);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2430)
}

pub fn helper_78_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(91);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2431)
}

pub fn helper_78_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(92);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2432)
}

pub fn helper_78_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(93);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2433)
}

pub fn helper_78_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(94);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2434)
}

pub fn helper_78_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(95);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2435)
}

pub fn helper_78_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(96);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2436)
}

pub fn helper_78_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(97);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2437)
}

pub fn helper_78_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(98);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2438)
}

pub fn helper_78_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(99);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2439)
}

pub fn helper_78_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(100);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2440)
}

pub fn helper_78_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(101);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2441)
}

pub fn helper_78_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(102);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2442)
}

pub fn helper_78_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(103);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2443)
}

pub fn helper_78_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(104);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2444)
}

pub fn helper_78_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(105);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2445)
}

pub fn helper_78_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(106);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2446)
}

pub fn helper_78_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(107);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2447)
}

pub fn helper_78_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(108);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2448)
}

pub fn helper_78_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(109);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2449)
}

pub fn helper_78_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(110);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2450)
}

pub fn helper_78_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(111);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2451)
}

pub fn helper_78_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(112);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2452)
}

pub fn helper_78_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(113);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2453)
}
