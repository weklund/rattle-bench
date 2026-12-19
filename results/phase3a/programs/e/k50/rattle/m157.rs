pub fn mix_157(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(174);
    acc = helper_157_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3669);
    acc = helper_157_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3670);
    acc = helper_157_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3671);
    acc = helper_157_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3672);
    acc = helper_157_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3673);
    acc = helper_157_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3674);
    acc = helper_157_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3675);
    acc = helper_157_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3676);
    acc = helper_157_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3677);
    acc = helper_157_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3678);
    acc = helper_157_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3679);
    acc = helper_157_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3680);
    acc = helper_157_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3681);
    acc = helper_157_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3682);
    acc = helper_157_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3683);
    acc = helper_157_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3684);
    acc = helper_157_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3685);
    acc = helper_157_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3686);
    acc = helper_157_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3687);
    acc = helper_157_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3688);
    acc = helper_157_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3689);
    acc = helper_157_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3690);
    acc = helper_157_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3691);
    acc = helper_157_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3692);
    acc = helper_157_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3693);
    acc = helper_157_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3694);
    acc = helper_157_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3695);
    acc = helper_157_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3696);
    acc = helper_157_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3697);
    acc = helper_157_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3698);
    acc = helper_157_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3699);
    acc = helper_157_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3700);
    acc = helper_157_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3701);
    acc = helper_157_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3702);
    acc = helper_157_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3703);
    acc = helper_157_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3704);
    acc
}

pub fn helper_157_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(157);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4867)
}

pub fn helper_157_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(158);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4868)
}

pub fn helper_157_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(159);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4869)
}

pub fn helper_157_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(160);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4870)
}

pub fn helper_157_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(161);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4871)
}

pub fn helper_157_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(162);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4872)
}

pub fn helper_157_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(163);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4873)
}

pub fn helper_157_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(164);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4874)
}

pub fn helper_157_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(165);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4875)
}

pub fn helper_157_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(166);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4876)
}

pub fn helper_157_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(167);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4877)
}

pub fn helper_157_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(168);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4878)
}

pub fn helper_157_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(169);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4879)
}

pub fn helper_157_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(170);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4880)
}

pub fn helper_157_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(171);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4881)
}

pub fn helper_157_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(172);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4882)
}

pub fn helper_157_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(173);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4883)
}

pub fn helper_157_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(174);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4884)
}

pub fn helper_157_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(175);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4885)
}

pub fn helper_157_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(176);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4886)
}

pub fn helper_157_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(177);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4887)
}

pub fn helper_157_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(178);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4888)
}

pub fn helper_157_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(179);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4889)
}

pub fn helper_157_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(180);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4890)
}

pub fn helper_157_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(181);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4891)
}

pub fn helper_157_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(182);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4892)
}

pub fn helper_157_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(183);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4893)
}

pub fn helper_157_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(184);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4894)
}

pub fn helper_157_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(185);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4895)
}

pub fn helper_157_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(186);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4896)
}

pub fn helper_157_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(187);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4897)
}

pub fn helper_157_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(188);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4898)
}

pub fn helper_157_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(189);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4899)
}

pub fn helper_157_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(190);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4900)
}

pub fn helper_157_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(191);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4901)
}

pub fn helper_157_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(192);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4902)
}
