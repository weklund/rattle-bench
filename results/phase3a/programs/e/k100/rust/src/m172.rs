pub fn mix_172(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(189);
    acc = helper_172_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3924);
    acc = helper_172_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3925);
    acc = helper_172_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3926);
    acc = helper_172_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3927);
    acc = helper_172_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3928);
    acc = helper_172_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3929);
    acc = helper_172_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3930);
    acc = helper_172_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3931);
    acc = helper_172_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3932);
    acc = helper_172_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3933);
    acc = helper_172_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3934);
    acc = helper_172_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3935);
    acc = helper_172_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3936);
    acc = helper_172_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3937);
    acc = helper_172_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3938);
    acc = helper_172_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3939);
    acc = helper_172_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3940);
    acc = helper_172_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3941);
    acc = helper_172_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3942);
    acc = helper_172_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3943);
    acc = helper_172_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3944);
    acc = helper_172_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3945);
    acc = helper_172_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3946);
    acc = helper_172_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3947);
    acc = helper_172_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3948);
    acc = helper_172_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3949);
    acc = helper_172_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3950);
    acc = helper_172_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3951);
    acc = helper_172_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3952);
    acc = helper_172_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3953);
    acc = helper_172_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3954);
    acc = helper_172_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3955);
    acc = helper_172_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3956);
    acc = helper_172_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3957);
    acc = helper_172_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3958);
    acc = helper_172_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3959);
    acc
}

pub fn helper_172_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(172);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5332)
}

pub fn helper_172_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(173);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5333)
}

pub fn helper_172_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(174);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5334)
}

pub fn helper_172_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(175);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5335)
}

pub fn helper_172_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(176);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5336)
}

pub fn helper_172_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(177);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5337)
}

pub fn helper_172_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(178);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5338)
}

pub fn helper_172_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(179);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5339)
}

pub fn helper_172_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(180);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5340)
}

pub fn helper_172_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(181);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5341)
}

pub fn helper_172_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(182);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5342)
}

pub fn helper_172_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(183);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5343)
}

pub fn helper_172_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(184);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5344)
}

pub fn helper_172_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(185);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5345)
}

pub fn helper_172_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(186);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5346)
}

pub fn helper_172_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(187);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5347)
}

pub fn helper_172_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(188);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5348)
}

pub fn helper_172_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(189);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5349)
}

pub fn helper_172_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(190);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5350)
}

pub fn helper_172_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(191);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5351)
}

pub fn helper_172_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(192);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5352)
}

pub fn helper_172_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(193);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5353)
}

pub fn helper_172_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(194);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5354)
}

pub fn helper_172_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(195);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5355)
}

pub fn helper_172_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(196);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5356)
}

pub fn helper_172_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(197);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5357)
}

pub fn helper_172_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(198);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5358)
}

pub fn helper_172_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(199);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5359)
}

pub fn helper_172_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(200);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5360)
}

pub fn helper_172_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(201);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5361)
}

pub fn helper_172_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(202);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5362)
}

pub fn helper_172_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(203);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5363)
}

pub fn helper_172_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(204);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5364)
}

pub fn helper_172_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(205);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5365)
}

pub fn helper_172_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(206);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5366)
}

pub fn helper_172_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(207);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5367)
}
