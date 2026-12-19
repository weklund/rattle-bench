pub fn mix_117(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(134);
    acc = helper_117_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2989);
    acc = helper_117_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2990);
    acc = helper_117_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2991);
    acc = helper_117_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2992);
    acc = helper_117_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2993);
    acc = helper_117_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2994);
    acc = helper_117_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2995);
    acc = helper_117_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2996);
    acc = helper_117_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2997);
    acc = helper_117_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2998);
    acc = helper_117_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2999);
    acc = helper_117_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3000);
    acc = helper_117_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3001);
    acc = helper_117_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3002);
    acc = helper_117_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3003);
    acc = helper_117_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3004);
    acc = helper_117_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3005);
    acc = helper_117_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3006);
    acc = helper_117_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3007);
    acc = helper_117_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3008);
    acc = helper_117_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3009);
    acc = helper_117_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3010);
    acc = helper_117_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3011);
    acc = helper_117_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3012);
    acc = helper_117_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3013);
    acc = helper_117_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3014);
    acc = helper_117_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3015);
    acc = helper_117_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3016);
    acc = helper_117_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3017);
    acc = helper_117_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3018);
    acc = helper_117_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3019);
    acc = helper_117_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3020);
    acc = helper_117_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3021);
    acc = helper_117_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3022);
    acc = helper_117_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3023);
    acc = helper_117_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3024);
    acc
}

pub fn helper_117_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(117);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3627)
}

pub fn helper_117_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(118);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3628)
}

pub fn helper_117_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(119);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3629)
}

pub fn helper_117_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(120);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3630)
}

pub fn helper_117_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(121);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3631)
}

pub fn helper_117_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(122);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3632)
}

pub fn helper_117_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(123);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3633)
}

pub fn helper_117_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(124);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3634)
}

pub fn helper_117_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(125);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3635)
}

pub fn helper_117_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(126);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3636)
}

pub fn helper_117_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(127);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3637)
}

pub fn helper_117_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(128);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3638)
}

pub fn helper_117_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(129);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3639)
}

pub fn helper_117_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(130);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3640)
}

pub fn helper_117_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(131);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3641)
}

pub fn helper_117_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(132);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3642)
}

pub fn helper_117_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(133);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3643)
}

pub fn helper_117_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(134);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3644)
}

pub fn helper_117_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(135);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3645)
}

pub fn helper_117_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(136);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3646)
}

pub fn helper_117_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(137);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3647)
}

pub fn helper_117_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(138);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3648)
}

pub fn helper_117_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(139);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3649)
}

pub fn helper_117_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(140);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3650)
}

pub fn helper_117_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(141);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3651)
}

pub fn helper_117_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(142);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3652)
}

pub fn helper_117_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(143);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3653)
}

pub fn helper_117_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(144);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3654)
}

pub fn helper_117_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(145);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3655)
}

pub fn helper_117_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(146);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3656)
}

pub fn helper_117_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(147);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3657)
}

pub fn helper_117_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(148);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3658)
}

pub fn helper_117_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(149);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3659)
}

pub fn helper_117_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(150);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3660)
}

pub fn helper_117_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(151);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3661)
}

pub fn helper_117_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(152);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3662)
}
