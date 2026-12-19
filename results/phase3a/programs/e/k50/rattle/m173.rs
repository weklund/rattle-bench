pub fn mix_173(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(190);
    acc = helper_173_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3941);
    acc = helper_173_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3942);
    acc = helper_173_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3943);
    acc = helper_173_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3944);
    acc = helper_173_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3945);
    acc = helper_173_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3946);
    acc = helper_173_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3947);
    acc = helper_173_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3948);
    acc = helper_173_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3949);
    acc = helper_173_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3950);
    acc = helper_173_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3951);
    acc = helper_173_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3952);
    acc = helper_173_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3953);
    acc = helper_173_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3954);
    acc = helper_173_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3955);
    acc = helper_173_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3956);
    acc = helper_173_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3957);
    acc = helper_173_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3958);
    acc = helper_173_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3959);
    acc = helper_173_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3960);
    acc = helper_173_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3961);
    acc = helper_173_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3962);
    acc = helper_173_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3963);
    acc = helper_173_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3964);
    acc = helper_173_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3965);
    acc = helper_173_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3966);
    acc = helper_173_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3967);
    acc = helper_173_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3968);
    acc = helper_173_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3969);
    acc = helper_173_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3970);
    acc = helper_173_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3971);
    acc = helper_173_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3972);
    acc = helper_173_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3973);
    acc = helper_173_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3974);
    acc = helper_173_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3975);
    acc = helper_173_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3976);
    acc
}

pub fn helper_173_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(173);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5363)
}

pub fn helper_173_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(174);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5364)
}

pub fn helper_173_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(175);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5365)
}

pub fn helper_173_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(176);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5366)
}

pub fn helper_173_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(177);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5367)
}

pub fn helper_173_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(178);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5368)
}

pub fn helper_173_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(179);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5369)
}

pub fn helper_173_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(180);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5370)
}

pub fn helper_173_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(181);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5371)
}

pub fn helper_173_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(182);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5372)
}

pub fn helper_173_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(183);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5373)
}

pub fn helper_173_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(184);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5374)
}

pub fn helper_173_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(185);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5375)
}

pub fn helper_173_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(186);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5376)
}

pub fn helper_173_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(187);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5377)
}

pub fn helper_173_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(188);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5378)
}

pub fn helper_173_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(189);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5379)
}

pub fn helper_173_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(190);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5380)
}

pub fn helper_173_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(191);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5381)
}

pub fn helper_173_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(192);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5382)
}

pub fn helper_173_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(193);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5383)
}

pub fn helper_173_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(194);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5384)
}

pub fn helper_173_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(195);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5385)
}

pub fn helper_173_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(196);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5386)
}

pub fn helper_173_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(197);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5387)
}

pub fn helper_173_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(198);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5388)
}

pub fn helper_173_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(199);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5389)
}

pub fn helper_173_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(200);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5390)
}

pub fn helper_173_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(201);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5391)
}

pub fn helper_173_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(202);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5392)
}

pub fn helper_173_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(203);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5393)
}

pub fn helper_173_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(204);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5394)
}

pub fn helper_173_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(205);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5395)
}

pub fn helper_173_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(206);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5396)
}

pub fn helper_173_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(207);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5397)
}

pub fn helper_173_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(208);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5398)
}
