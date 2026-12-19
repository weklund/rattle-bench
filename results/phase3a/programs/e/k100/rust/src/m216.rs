pub fn mix_216(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(233);
    acc = helper_216_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4672);
    acc = helper_216_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4673);
    acc = helper_216_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4674);
    acc = helper_216_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4675);
    acc = helper_216_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4676);
    acc = helper_216_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4677);
    acc = helper_216_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4678);
    acc = helper_216_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4679);
    acc = helper_216_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4680);
    acc = helper_216_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4681);
    acc = helper_216_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4682);
    acc = helper_216_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4683);
    acc = helper_216_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4684);
    acc = helper_216_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4685);
    acc = helper_216_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4686);
    acc = helper_216_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4687);
    acc = helper_216_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4688);
    acc = helper_216_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4689);
    acc = helper_216_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4690);
    acc = helper_216_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4691);
    acc = helper_216_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4692);
    acc = helper_216_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4693);
    acc = helper_216_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4694);
    acc = helper_216_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4695);
    acc = helper_216_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4696);
    acc = helper_216_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4697);
    acc = helper_216_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4698);
    acc = helper_216_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4699);
    acc = helper_216_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4700);
    acc = helper_216_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4701);
    acc = helper_216_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4702);
    acc = helper_216_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4703);
    acc = helper_216_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4704);
    acc = helper_216_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4705);
    acc = helper_216_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4706);
    acc = helper_216_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4707);
    acc
}

pub fn helper_216_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(216);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6696)
}

pub fn helper_216_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(217);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6697)
}

pub fn helper_216_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(218);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6698)
}

pub fn helper_216_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(219);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6699)
}

pub fn helper_216_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(220);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6700)
}

pub fn helper_216_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(221);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6701)
}

pub fn helper_216_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(222);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6702)
}

pub fn helper_216_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(223);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6703)
}

pub fn helper_216_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(224);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6704)
}

pub fn helper_216_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(225);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6705)
}

pub fn helper_216_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(226);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6706)
}

pub fn helper_216_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(227);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6707)
}

pub fn helper_216_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(228);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6708)
}

pub fn helper_216_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(229);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6709)
}

pub fn helper_216_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(230);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6710)
}

pub fn helper_216_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(231);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6711)
}

pub fn helper_216_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(232);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6712)
}

pub fn helper_216_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(233);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6713)
}

pub fn helper_216_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(234);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6714)
}

pub fn helper_216_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(235);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6715)
}

pub fn helper_216_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(236);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6716)
}

pub fn helper_216_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(237);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6717)
}

pub fn helper_216_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(238);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6718)
}

pub fn helper_216_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(239);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6719)
}

pub fn helper_216_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(240);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6720)
}

pub fn helper_216_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(241);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6721)
}

pub fn helper_216_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(242);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6722)
}

pub fn helper_216_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(243);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6723)
}

pub fn helper_216_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(244);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6724)
}

pub fn helper_216_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(245);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6725)
}

pub fn helper_216_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(246);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6726)
}

pub fn helper_216_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(247);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6727)
}

pub fn helper_216_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(248);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6728)
}

pub fn helper_216_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(249);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6729)
}

pub fn helper_216_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(250);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6730)
}

pub fn helper_216_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(251);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6731)
}
