pub fn mix_174(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(191);
    acc = helper_174_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3958);
    acc = helper_174_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3959);
    acc = helper_174_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3960);
    acc = helper_174_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3961);
    acc = helper_174_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3962);
    acc = helper_174_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3963);
    acc = helper_174_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3964);
    acc = helper_174_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3965);
    acc = helper_174_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3966);
    acc = helper_174_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3967);
    acc = helper_174_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3968);
    acc = helper_174_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3969);
    acc = helper_174_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3970);
    acc = helper_174_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3971);
    acc = helper_174_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3972);
    acc = helper_174_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3973);
    acc = helper_174_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3974);
    acc = helper_174_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3975);
    acc = helper_174_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3976);
    acc = helper_174_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3977);
    acc = helper_174_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3978);
    acc = helper_174_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3979);
    acc = helper_174_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3980);
    acc = helper_174_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3981);
    acc = helper_174_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3982);
    acc = helper_174_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3983);
    acc = helper_174_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3984);
    acc = helper_174_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3985);
    acc = helper_174_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3986);
    acc = helper_174_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3987);
    acc = helper_174_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3988);
    acc = helper_174_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3989);
    acc = helper_174_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3990);
    acc = helper_174_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3991);
    acc = helper_174_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3992);
    acc = helper_174_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3993);
    acc
}

pub fn helper_174_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(174);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5394)
}

pub fn helper_174_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(175);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5395)
}

pub fn helper_174_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(176);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5396)
}

pub fn helper_174_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(177);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5397)
}

pub fn helper_174_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(178);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5398)
}

pub fn helper_174_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(179);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5399)
}

pub fn helper_174_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(180);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5400)
}

pub fn helper_174_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(181);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5401)
}

pub fn helper_174_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(182);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5402)
}

pub fn helper_174_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(183);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5403)
}

pub fn helper_174_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(184);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5404)
}

pub fn helper_174_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(185);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5405)
}

pub fn helper_174_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(186);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5406)
}

pub fn helper_174_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(187);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5407)
}

pub fn helper_174_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(188);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5408)
}

pub fn helper_174_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(189);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5409)
}

pub fn helper_174_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(190);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5410)
}

pub fn helper_174_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(191);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5411)
}

pub fn helper_174_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(192);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5412)
}

pub fn helper_174_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(193);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5413)
}

pub fn helper_174_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(194);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5414)
}

pub fn helper_174_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(195);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5415)
}

pub fn helper_174_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(196);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5416)
}

pub fn helper_174_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(197);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5417)
}

pub fn helper_174_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(198);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5418)
}

pub fn helper_174_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(199);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5419)
}

pub fn helper_174_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(200);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5420)
}

pub fn helper_174_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(201);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5421)
}

pub fn helper_174_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(202);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5422)
}

pub fn helper_174_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(203);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5423)
}

pub fn helper_174_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(204);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5424)
}

pub fn helper_174_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(205);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5425)
}

pub fn helper_174_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(206);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5426)
}

pub fn helper_174_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(207);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5427)
}

pub fn helper_174_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(208);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5428)
}

pub fn helper_174_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(209);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5429)
}
