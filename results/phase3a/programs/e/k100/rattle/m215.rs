pub fn mix_215(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(232);
    acc = helper_215_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4655);
    acc = helper_215_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4656);
    acc = helper_215_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4657);
    acc = helper_215_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4658);
    acc = helper_215_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4659);
    acc = helper_215_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4660);
    acc = helper_215_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4661);
    acc = helper_215_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4662);
    acc = helper_215_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4663);
    acc = helper_215_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4664);
    acc = helper_215_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4665);
    acc = helper_215_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4666);
    acc = helper_215_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4667);
    acc = helper_215_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4668);
    acc = helper_215_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4669);
    acc = helper_215_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4670);
    acc = helper_215_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4671);
    acc = helper_215_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4672);
    acc = helper_215_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4673);
    acc = helper_215_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4674);
    acc = helper_215_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4675);
    acc = helper_215_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4676);
    acc = helper_215_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4677);
    acc = helper_215_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4678);
    acc = helper_215_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4679);
    acc = helper_215_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4680);
    acc = helper_215_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4681);
    acc = helper_215_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4682);
    acc = helper_215_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4683);
    acc = helper_215_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4684);
    acc = helper_215_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4685);
    acc = helper_215_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4686);
    acc = helper_215_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4687);
    acc = helper_215_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4688);
    acc = helper_215_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4689);
    acc = helper_215_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4690);
    acc
}

pub fn helper_215_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(215);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6665)
}

pub fn helper_215_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(216);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6666)
}

pub fn helper_215_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(217);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6667)
}

pub fn helper_215_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(218);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6668)
}

pub fn helper_215_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(219);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6669)
}

pub fn helper_215_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(220);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6670)
}

pub fn helper_215_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(221);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6671)
}

pub fn helper_215_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(222);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6672)
}

pub fn helper_215_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(223);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6673)
}

pub fn helper_215_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(224);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6674)
}

pub fn helper_215_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(225);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6675)
}

pub fn helper_215_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(226);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6676)
}

pub fn helper_215_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(227);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6677)
}

pub fn helper_215_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(228);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6678)
}

pub fn helper_215_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(229);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6679)
}

pub fn helper_215_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(230);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6680)
}

pub fn helper_215_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(231);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6681)
}

pub fn helper_215_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(232);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6682)
}

pub fn helper_215_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(233);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6683)
}

pub fn helper_215_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(234);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6684)
}

pub fn helper_215_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(235);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6685)
}

pub fn helper_215_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(236);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6686)
}

pub fn helper_215_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(237);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6687)
}

pub fn helper_215_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(238);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6688)
}

pub fn helper_215_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(239);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6689)
}

pub fn helper_215_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(240);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6690)
}

pub fn helper_215_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(241);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6691)
}

pub fn helper_215_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(242);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6692)
}

pub fn helper_215_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(243);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6693)
}

pub fn helper_215_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(244);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6694)
}

pub fn helper_215_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(245);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6695)
}

pub fn helper_215_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(246);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6696)
}

pub fn helper_215_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(247);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6697)
}

pub fn helper_215_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(248);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6698)
}

pub fn helper_215_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(249);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6699)
}

pub fn helper_215_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(250);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6700)
}
