pub fn mix_154(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(171);
    acc = helper_154_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3618);
    acc = helper_154_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3619);
    acc = helper_154_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3620);
    acc = helper_154_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3621);
    acc = helper_154_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3622);
    acc = helper_154_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3623);
    acc = helper_154_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3624);
    acc = helper_154_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3625);
    acc = helper_154_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3626);
    acc = helper_154_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3627);
    acc = helper_154_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3628);
    acc = helper_154_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3629);
    acc = helper_154_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3630);
    acc = helper_154_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3631);
    acc = helper_154_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3632);
    acc = helper_154_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3633);
    acc = helper_154_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3634);
    acc = helper_154_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3635);
    acc = helper_154_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3636);
    acc = helper_154_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3637);
    acc = helper_154_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3638);
    acc = helper_154_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3639);
    acc = helper_154_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3640);
    acc = helper_154_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3641);
    acc = helper_154_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3642);
    acc = helper_154_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3643);
    acc = helper_154_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3644);
    acc = helper_154_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3645);
    acc = helper_154_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3646);
    acc = helper_154_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3647);
    acc = helper_154_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3648);
    acc = helper_154_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3649);
    acc = helper_154_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3650);
    acc = helper_154_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3651);
    acc = helper_154_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3652);
    acc = helper_154_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3653);
    acc
}

pub fn helper_154_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(154);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4774)
}

pub fn helper_154_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(155);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4775)
}

pub fn helper_154_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(156);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4776)
}

pub fn helper_154_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(157);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4777)
}

pub fn helper_154_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(158);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4778)
}

pub fn helper_154_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(159);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4779)
}

pub fn helper_154_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(160);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4780)
}

pub fn helper_154_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(161);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4781)
}

pub fn helper_154_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(162);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4782)
}

pub fn helper_154_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(163);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4783)
}

pub fn helper_154_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(164);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4784)
}

pub fn helper_154_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(165);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4785)
}

pub fn helper_154_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(166);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4786)
}

pub fn helper_154_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(167);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4787)
}

pub fn helper_154_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(168);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4788)
}

pub fn helper_154_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(169);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4789)
}

pub fn helper_154_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(170);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4790)
}

pub fn helper_154_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(171);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4791)
}

pub fn helper_154_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(172);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4792)
}

pub fn helper_154_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(173);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4793)
}

pub fn helper_154_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(174);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4794)
}

pub fn helper_154_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(175);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4795)
}

pub fn helper_154_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(176);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4796)
}

pub fn helper_154_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(177);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4797)
}

pub fn helper_154_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(178);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4798)
}

pub fn helper_154_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(179);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4799)
}

pub fn helper_154_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(180);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4800)
}

pub fn helper_154_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(181);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4801)
}

pub fn helper_154_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(182);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4802)
}

pub fn helper_154_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(183);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4803)
}

pub fn helper_154_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(184);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4804)
}

pub fn helper_154_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(185);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4805)
}

pub fn helper_154_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(186);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4806)
}

pub fn helper_154_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(187);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4807)
}

pub fn helper_154_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(188);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4808)
}

pub fn helper_154_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(189);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4809)
}
