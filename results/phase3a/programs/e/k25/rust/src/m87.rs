pub fn mix_87(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(104);
    acc = helper_87_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2479);
    acc = helper_87_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2480);
    acc = helper_87_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2481);
    acc = helper_87_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2482);
    acc = helper_87_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2483);
    acc = helper_87_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2484);
    acc = helper_87_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2485);
    acc = helper_87_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2486);
    acc = helper_87_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2487);
    acc = helper_87_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2488);
    acc = helper_87_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2489);
    acc = helper_87_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2490);
    acc = helper_87_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2491);
    acc = helper_87_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2492);
    acc = helper_87_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2493);
    acc = helper_87_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2494);
    acc = helper_87_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2495);
    acc = helper_87_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2496);
    acc = helper_87_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2497);
    acc = helper_87_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2498);
    acc = helper_87_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2499);
    acc = helper_87_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2500);
    acc = helper_87_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2501);
    acc = helper_87_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2502);
    acc = helper_87_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2503);
    acc = helper_87_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2504);
    acc = helper_87_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2505);
    acc = helper_87_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2506);
    acc = helper_87_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2507);
    acc = helper_87_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2508);
    acc = helper_87_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2509);
    acc = helper_87_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2510);
    acc = helper_87_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2511);
    acc = helper_87_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2512);
    acc = helper_87_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2513);
    acc = helper_87_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2514);
    acc
}

pub fn helper_87_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(87);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2697)
}

pub fn helper_87_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(88);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2698)
}

pub fn helper_87_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(89);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2699)
}

pub fn helper_87_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(90);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2700)
}

pub fn helper_87_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(91);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2701)
}

pub fn helper_87_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(92);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2702)
}

pub fn helper_87_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(93);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2703)
}

pub fn helper_87_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(94);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2704)
}

pub fn helper_87_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(95);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2705)
}

pub fn helper_87_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(96);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2706)
}

pub fn helper_87_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(97);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2707)
}

pub fn helper_87_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(98);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2708)
}

pub fn helper_87_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(99);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2709)
}

pub fn helper_87_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(100);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2710)
}

pub fn helper_87_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(101);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2711)
}

pub fn helper_87_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(102);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2712)
}

pub fn helper_87_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(103);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2713)
}

pub fn helper_87_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(104);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2714)
}

pub fn helper_87_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(105);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2715)
}

pub fn helper_87_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(106);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2716)
}

pub fn helper_87_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(107);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2717)
}

pub fn helper_87_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(108);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2718)
}

pub fn helper_87_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(109);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2719)
}

pub fn helper_87_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(110);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2720)
}

pub fn helper_87_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(111);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2721)
}

pub fn helper_87_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(112);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2722)
}

pub fn helper_87_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(113);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2723)
}

pub fn helper_87_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(114);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2724)
}

pub fn helper_87_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(115);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2725)
}

pub fn helper_87_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(116);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2726)
}

pub fn helper_87_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(117);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2727)
}

pub fn helper_87_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(118);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2728)
}

pub fn helper_87_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(119);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2729)
}

pub fn helper_87_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(120);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2730)
}

pub fn helper_87_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(121);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2731)
}

pub fn helper_87_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(122);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2732)
}
