pub fn mix_171(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(188);
    acc = helper_171_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3907);
    acc = helper_171_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3908);
    acc = helper_171_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3909);
    acc = helper_171_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3910);
    acc = helper_171_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3911);
    acc = helper_171_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3912);
    acc = helper_171_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3913);
    acc = helper_171_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3914);
    acc = helper_171_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3915);
    acc = helper_171_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3916);
    acc = helper_171_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3917);
    acc = helper_171_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3918);
    acc = helper_171_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3919);
    acc = helper_171_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3920);
    acc = helper_171_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3921);
    acc = helper_171_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3922);
    acc = helper_171_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3923);
    acc = helper_171_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3924);
    acc = helper_171_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3925);
    acc = helper_171_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3926);
    acc = helper_171_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3927);
    acc = helper_171_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3928);
    acc = helper_171_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3929);
    acc = helper_171_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3930);
    acc = helper_171_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3931);
    acc = helper_171_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3932);
    acc = helper_171_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3933);
    acc = helper_171_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3934);
    acc = helper_171_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3935);
    acc = helper_171_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3936);
    acc = helper_171_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3937);
    acc = helper_171_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3938);
    acc = helper_171_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3939);
    acc = helper_171_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3940);
    acc = helper_171_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3941);
    acc = helper_171_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3942);
    acc
}

pub fn helper_171_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(171);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5301)
}

pub fn helper_171_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(172);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5302)
}

pub fn helper_171_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(173);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5303)
}

pub fn helper_171_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(174);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5304)
}

pub fn helper_171_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(175);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5305)
}

pub fn helper_171_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(176);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5306)
}

pub fn helper_171_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(177);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5307)
}

pub fn helper_171_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(178);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5308)
}

pub fn helper_171_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(179);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5309)
}

pub fn helper_171_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(180);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5310)
}

pub fn helper_171_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(181);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5311)
}

pub fn helper_171_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(182);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5312)
}

pub fn helper_171_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(183);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5313)
}

pub fn helper_171_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(184);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5314)
}

pub fn helper_171_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(185);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5315)
}

pub fn helper_171_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(186);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5316)
}

pub fn helper_171_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(187);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5317)
}

pub fn helper_171_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(188);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5318)
}

pub fn helper_171_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(189);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5319)
}

pub fn helper_171_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(190);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5320)
}

pub fn helper_171_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(191);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5321)
}

pub fn helper_171_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(192);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5322)
}

pub fn helper_171_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(193);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5323)
}

pub fn helper_171_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(194);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5324)
}

pub fn helper_171_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(195);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5325)
}

pub fn helper_171_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(196);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5326)
}

pub fn helper_171_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(197);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5327)
}

pub fn helper_171_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(198);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5328)
}

pub fn helper_171_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(199);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5329)
}

pub fn helper_171_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(200);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5330)
}

pub fn helper_171_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(201);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5331)
}

pub fn helper_171_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(202);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5332)
}

pub fn helper_171_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(203);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5333)
}

pub fn helper_171_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(204);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5334)
}

pub fn helper_171_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(205);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5335)
}

pub fn helper_171_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(206);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5336)
}
