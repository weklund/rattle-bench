pub fn mix_93(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(110);
    acc = helper_93_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2581);
    acc = helper_93_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2582);
    acc = helper_93_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2583);
    acc = helper_93_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2584);
    acc = helper_93_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2585);
    acc = helper_93_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2586);
    acc = helper_93_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2587);
    acc = helper_93_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2588);
    acc = helper_93_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2589);
    acc = helper_93_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2590);
    acc = helper_93_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2591);
    acc = helper_93_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2592);
    acc = helper_93_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2593);
    acc = helper_93_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2594);
    acc = helper_93_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2595);
    acc = helper_93_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2596);
    acc = helper_93_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2597);
    acc = helper_93_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2598);
    acc = helper_93_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2599);
    acc = helper_93_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2600);
    acc = helper_93_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2601);
    acc = helper_93_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2602);
    acc = helper_93_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2603);
    acc = helper_93_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2604);
    acc = helper_93_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2605);
    acc = helper_93_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2606);
    acc = helper_93_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2607);
    acc = helper_93_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2608);
    acc = helper_93_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2609);
    acc = helper_93_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2610);
    acc = helper_93_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2611);
    acc = helper_93_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2612);
    acc = helper_93_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2613);
    acc = helper_93_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2614);
    acc = helper_93_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2615);
    acc = helper_93_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2616);
    acc
}

pub fn helper_93_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(93);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2883)
}

pub fn helper_93_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(94);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2884)
}

pub fn helper_93_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(95);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2885)
}

pub fn helper_93_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(96);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2886)
}

pub fn helper_93_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(97);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2887)
}

pub fn helper_93_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(98);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2888)
}

pub fn helper_93_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(99);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2889)
}

pub fn helper_93_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(100);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2890)
}

pub fn helper_93_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(101);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2891)
}

pub fn helper_93_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(102);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2892)
}

pub fn helper_93_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(103);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2893)
}

pub fn helper_93_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(104);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2894)
}

pub fn helper_93_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(105);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2895)
}

pub fn helper_93_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(106);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2896)
}

pub fn helper_93_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(107);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2897)
}

pub fn helper_93_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(108);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2898)
}

pub fn helper_93_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(109);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2899)
}

pub fn helper_93_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(110);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2900)
}

pub fn helper_93_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(111);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2901)
}

pub fn helper_93_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(112);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2902)
}

pub fn helper_93_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(113);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2903)
}

pub fn helper_93_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(114);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2904)
}

pub fn helper_93_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(115);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2905)
}

pub fn helper_93_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(116);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2906)
}

pub fn helper_93_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(117);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2907)
}

pub fn helper_93_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(118);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2908)
}

pub fn helper_93_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(119);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2909)
}

pub fn helper_93_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(120);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2910)
}

pub fn helper_93_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(121);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2911)
}

pub fn helper_93_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(122);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2912)
}

pub fn helper_93_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(123);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2913)
}

pub fn helper_93_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(124);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2914)
}

pub fn helper_93_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(125);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2915)
}

pub fn helper_93_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(126);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2916)
}

pub fn helper_93_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(127);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2917)
}

pub fn helper_93_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(128);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2918)
}
