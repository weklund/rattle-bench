pub fn mix_159(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(176);
    acc = helper_159_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3703);
    acc = helper_159_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3704);
    acc = helper_159_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3705);
    acc = helper_159_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3706);
    acc = helper_159_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3707);
    acc = helper_159_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3708);
    acc = helper_159_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3709);
    acc = helper_159_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3710);
    acc = helper_159_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3711);
    acc = helper_159_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3712);
    acc = helper_159_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3713);
    acc = helper_159_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3714);
    acc = helper_159_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3715);
    acc = helper_159_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3716);
    acc = helper_159_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3717);
    acc = helper_159_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3718);
    acc = helper_159_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3719);
    acc = helper_159_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3720);
    acc = helper_159_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3721);
    acc = helper_159_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3722);
    acc = helper_159_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3723);
    acc = helper_159_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3724);
    acc = helper_159_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3725);
    acc = helper_159_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3726);
    acc = helper_159_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3727);
    acc = helper_159_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3728);
    acc = helper_159_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3729);
    acc = helper_159_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3730);
    acc = helper_159_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3731);
    acc = helper_159_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3732);
    acc = helper_159_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3733);
    acc = helper_159_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3734);
    acc = helper_159_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3735);
    acc = helper_159_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3736);
    acc = helper_159_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3737);
    acc = helper_159_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3738);
    acc
}

pub fn helper_159_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(159);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4929)
}

pub fn helper_159_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(160);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4930)
}

pub fn helper_159_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(161);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4931)
}

pub fn helper_159_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(162);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4932)
}

pub fn helper_159_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(163);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4933)
}

pub fn helper_159_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(164);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4934)
}

pub fn helper_159_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(165);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4935)
}

pub fn helper_159_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(166);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4936)
}

pub fn helper_159_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(167);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4937)
}

pub fn helper_159_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(168);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4938)
}

pub fn helper_159_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(169);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4939)
}

pub fn helper_159_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(170);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4940)
}

pub fn helper_159_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(171);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4941)
}

pub fn helper_159_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(172);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4942)
}

pub fn helper_159_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(173);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4943)
}

pub fn helper_159_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(174);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4944)
}

pub fn helper_159_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(175);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4945)
}

pub fn helper_159_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(176);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4946)
}

pub fn helper_159_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(177);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4947)
}

pub fn helper_159_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(178);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4948)
}

pub fn helper_159_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(179);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4949)
}

pub fn helper_159_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(180);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4950)
}

pub fn helper_159_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(181);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4951)
}

pub fn helper_159_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(182);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4952)
}

pub fn helper_159_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(183);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4953)
}

pub fn helper_159_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(184);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4954)
}

pub fn helper_159_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(185);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4955)
}

pub fn helper_159_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(186);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4956)
}

pub fn helper_159_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(187);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4957)
}

pub fn helper_159_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(188);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4958)
}

pub fn helper_159_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(189);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4959)
}

pub fn helper_159_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(190);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4960)
}

pub fn helper_159_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(191);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4961)
}

pub fn helper_159_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(192);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4962)
}

pub fn helper_159_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(193);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4963)
}

pub fn helper_159_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(194);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4964)
}
