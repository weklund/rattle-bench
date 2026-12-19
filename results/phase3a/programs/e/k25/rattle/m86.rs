pub fn mix_86(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(103);
    acc = helper_86_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2462);
    acc = helper_86_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2463);
    acc = helper_86_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2464);
    acc = helper_86_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2465);
    acc = helper_86_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2466);
    acc = helper_86_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2467);
    acc = helper_86_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2468);
    acc = helper_86_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2469);
    acc = helper_86_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2470);
    acc = helper_86_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2471);
    acc = helper_86_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2472);
    acc = helper_86_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2473);
    acc = helper_86_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2474);
    acc = helper_86_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2475);
    acc = helper_86_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2476);
    acc = helper_86_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2477);
    acc = helper_86_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2478);
    acc = helper_86_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2479);
    acc = helper_86_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2480);
    acc = helper_86_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2481);
    acc = helper_86_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2482);
    acc = helper_86_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2483);
    acc = helper_86_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2484);
    acc = helper_86_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2485);
    acc = helper_86_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2486);
    acc = helper_86_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2487);
    acc = helper_86_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2488);
    acc = helper_86_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2489);
    acc = helper_86_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2490);
    acc = helper_86_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2491);
    acc = helper_86_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2492);
    acc = helper_86_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2493);
    acc = helper_86_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2494);
    acc = helper_86_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2495);
    acc = helper_86_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2496);
    acc = helper_86_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2497);
    acc
}

pub fn helper_86_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(86);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2666)
}

pub fn helper_86_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(87);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2667)
}

pub fn helper_86_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(88);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2668)
}

pub fn helper_86_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(89);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2669)
}

pub fn helper_86_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(90);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2670)
}

pub fn helper_86_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(91);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2671)
}

pub fn helper_86_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(92);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2672)
}

pub fn helper_86_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(93);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2673)
}

pub fn helper_86_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(94);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2674)
}

pub fn helper_86_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(95);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2675)
}

pub fn helper_86_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(96);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2676)
}

pub fn helper_86_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(97);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2677)
}

pub fn helper_86_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(98);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2678)
}

pub fn helper_86_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(99);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2679)
}

pub fn helper_86_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(100);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2680)
}

pub fn helper_86_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(101);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2681)
}

pub fn helper_86_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(102);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2682)
}

pub fn helper_86_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(103);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2683)
}

pub fn helper_86_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(104);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2684)
}

pub fn helper_86_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(105);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2685)
}

pub fn helper_86_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(106);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2686)
}

pub fn helper_86_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(107);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2687)
}

pub fn helper_86_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(108);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2688)
}

pub fn helper_86_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(109);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2689)
}

pub fn helper_86_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(110);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2690)
}

pub fn helper_86_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(111);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2691)
}

pub fn helper_86_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(112);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2692)
}

pub fn helper_86_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(113);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2693)
}

pub fn helper_86_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(114);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2694)
}

pub fn helper_86_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(115);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2695)
}

pub fn helper_86_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(116);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2696)
}

pub fn helper_86_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(117);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2697)
}

pub fn helper_86_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(118);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2698)
}

pub fn helper_86_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(119);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2699)
}

pub fn helper_86_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(120);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2700)
}

pub fn helper_86_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(121);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2701)
}
