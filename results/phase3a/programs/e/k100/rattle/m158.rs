pub fn mix_158(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(175);
    acc = helper_158_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3686);
    acc = helper_158_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3687);
    acc = helper_158_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3688);
    acc = helper_158_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3689);
    acc = helper_158_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3690);
    acc = helper_158_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3691);
    acc = helper_158_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3692);
    acc = helper_158_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3693);
    acc = helper_158_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3694);
    acc = helper_158_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3695);
    acc = helper_158_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3696);
    acc = helper_158_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3697);
    acc = helper_158_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3698);
    acc = helper_158_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3699);
    acc = helper_158_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3700);
    acc = helper_158_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3701);
    acc = helper_158_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3702);
    acc = helper_158_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3703);
    acc = helper_158_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3704);
    acc = helper_158_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3705);
    acc = helper_158_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3706);
    acc = helper_158_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3707);
    acc = helper_158_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3708);
    acc = helper_158_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3709);
    acc = helper_158_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3710);
    acc = helper_158_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3711);
    acc = helper_158_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3712);
    acc = helper_158_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3713);
    acc = helper_158_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3714);
    acc = helper_158_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3715);
    acc = helper_158_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3716);
    acc = helper_158_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3717);
    acc = helper_158_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3718);
    acc = helper_158_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3719);
    acc = helper_158_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3720);
    acc = helper_158_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3721);
    acc
}

pub fn helper_158_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(158);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4898)
}

pub fn helper_158_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(159);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4899)
}

pub fn helper_158_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(160);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4900)
}

pub fn helper_158_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(161);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4901)
}

pub fn helper_158_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(162);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4902)
}

pub fn helper_158_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(163);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4903)
}

pub fn helper_158_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(164);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4904)
}

pub fn helper_158_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(165);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4905)
}

pub fn helper_158_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(166);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4906)
}

pub fn helper_158_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(167);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4907)
}

pub fn helper_158_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(168);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4908)
}

pub fn helper_158_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(169);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4909)
}

pub fn helper_158_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(170);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4910)
}

pub fn helper_158_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(171);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4911)
}

pub fn helper_158_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(172);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4912)
}

pub fn helper_158_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(173);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4913)
}

pub fn helper_158_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(174);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4914)
}

pub fn helper_158_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(175);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4915)
}

pub fn helper_158_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(176);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4916)
}

pub fn helper_158_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(177);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4917)
}

pub fn helper_158_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(178);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4918)
}

pub fn helper_158_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(179);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4919)
}

pub fn helper_158_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(180);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4920)
}

pub fn helper_158_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(181);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4921)
}

pub fn helper_158_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(182);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4922)
}

pub fn helper_158_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(183);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4923)
}

pub fn helper_158_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(184);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4924)
}

pub fn helper_158_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(185);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4925)
}

pub fn helper_158_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(186);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4926)
}

pub fn helper_158_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(187);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4927)
}

pub fn helper_158_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(188);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4928)
}

pub fn helper_158_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(189);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4929)
}

pub fn helper_158_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(190);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4930)
}

pub fn helper_158_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(191);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4931)
}

pub fn helper_158_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(192);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4932)
}

pub fn helper_158_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(193);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4933)
}
