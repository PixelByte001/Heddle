<!-- exact translation from Lean 4.35.0 -->

## Declaration `fin_wraps`

Axioms used: propext.

```text
[1] the constant Eq at universe levels (1).
[2] the constant Fin.
[3] the constant OfNat.ofNat at universe levels (0).
[4] the constant Nat.
[5] [3] applied to [4].
[6] the natural number literal 3.
[7] [5] applied to [6].
[8] the constant instOfNatNat.
[9] [8] applied to [6].
[10] [7] applied to [9].
[11] [2] applied to [10].
[12] [1] applied to [11].
[13] the constant HAdd.hAdd at universe levels (0, 0, 0).
[14] [13] applied to [11].
[15] [14] applied to [11].
[16] [15] applied to [11].
[17] the constant instHAdd at universe levels (0).
[18] [17] applied to [11].
[19] the constant Fin.instAdd.
[20] [19] applied to [10].
[21] [18] applied to [20].
[22] [16] applied to [21].
[23] [3] applied to [11].
[24] the natural number literal 2.
[25] [23] applied to [24].
[26] the constant Fin.instOfNat.
[27] [26] applied to [10].
[28] the constant Nat.instNeZeroSucc.
[29] [5] applied to [24].
[30] [8] applied to [24].
[31] [29] applied to [30].
[32] [28] applied to [31].
[33] [27] applied to [32].
[34] [33] applied to [24].
[35] [25] applied to [34].
[36] [22] applied to [35].
[37] [36] applied to [35].
[38] [12] applied to [37].
[39] the natural number literal 1.
[40] [23] applied to [39].
[41] [33] applied to [39].
[42] [40] applied to [41].
[43] [38] applied to [42].
The type (statement) of fin_wraps is [43].
[44] the constant rfl at universe levels (1).
[45] [44] applied to [11].
[46] [45] applied to [37].
The value (proof or definition) of fin_wraps is [46].
```

## Declaration `Tree`

Axioms used: none.

```text
[1] the universe Sort 1.
The type (statement) of Tree is [1].
```

## Declaration `Tree.mirror`

Axioms used: none.

```text
[1] the constant Tree.
[2] for every explicit argument "r" of type [1], the type [1].
The type (statement) of Tree.mirror is [2].
[3] the constant Tree.brecOn at universe levels (1).
[4] the function of one explicit argument "x._@.Basics.667619993._hygCtx._hyg.5" of type [1], returning [1].
[5] [3] applied to [4].
[6] the variable bound 0 binders out (0 = nearest).
[7] [5] applied to [6].
[8] the constant Tree.mirror._f.
[9] [7] applied to [8].
[10] the function of one explicit argument "x._@.Basics.667619993._hygCtx._hyg.5" of type [1], returning [9].
The value (proof or definition) of Tree.mirror is [10].
```

## Declaration `and_swap`

Axioms used: none.

```text
[1] the universe Sort 0.
[2] the constant And.
[3] the variable bound 1 binders out (0 = nearest).
[4] [2] applied to [3].
[5] the variable bound 0 binders out (0 = nearest).
[6] [4] applied to [5].
[7] the variable bound 2 binders out (0 = nearest).
[8] [4] applied to [7].
[9] for every explicit argument "h" of type [6], the type [8].
[10] for every explicit argument "q" of type [1], the type [9].
[11] for every explicit argument "p" of type [1], the type [10].
The type (statement) of and_swap is [11].
[12] the constant And.intro.
[13] [12] applied to [3].
[14] [13] applied to [7].
[15] the constant And.right.
[16] [15] applied to [7].
[17] [16] applied to [3].
[18] [17] applied to [5].
[19] [14] applied to [18].
[20] the constant And.left.
[21] [20] applied to [7].
[22] [21] applied to [3].
[23] [22] applied to [5].
[24] [19] applied to [23].
[25] the function of one explicit argument "h" of type [6], returning [24].
[26] the function of one explicit argument "q" of type [1], returning [25].
[27] the function of one explicit argument "p" of type [1], returning [26].
The value (proof or definition) of and_swap is [27].
```

## Declaration `secret`

Axioms used: none.

```text
[1] the constant Nat.
The type (statement) of secret is [1].
[2] the constant Inhabited.default at universe levels (1).
[3] [2] applied to [1].
[4] the constant instInhabitedNat.
[5] [3] applied to [4].
The value (proof or definition) of secret is [5].
```

## Declaration `_private.Basics.0.hidden`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the constant HAdd.hAdd at universe levels (0, 0, 0).
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] the constant instHAdd at universe levels (0).
[9] [8] applied to [1].
[10] the constant instAddNat.
[11] [9] applied to [10].
[12] [7] applied to [11].
[13] the constant OfNat.ofNat at universe levels (0).
[14] [13] applied to [1].
[15] the natural number literal 0.
[16] [14] applied to [15].
[17] the constant instOfNatNat.
[18] [17] applied to [15].
[19] [16] applied to [18].
[20] [12] applied to [19].
[21] the variable bound 0 binders out (0 = nearest).
[22] [20] applied to [21].
[23] [3] applied to [22].
[24] [23] applied to [21].
[25] for every explicit argument "n" of type [1], the type [24].
The type (statement) of _private.Basics.0.hidden is [25].
[26] the constant Nat.zero_add.
[27] [26] applied to [21].
[28] the function of one explicit argument "n" of type [1], returning [27].
The value (proof or definition) of _private.Basics.0.hidden is [28].
```

## Declaration `uses_hidden`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the constant HAdd.hAdd at universe levels (0, 0, 0).
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] the constant instHAdd at universe levels (0).
[9] [8] applied to [1].
[10] the constant instAddNat.
[11] [9] applied to [10].
[12] [7] applied to [11].
[13] the constant OfNat.ofNat at universe levels (0).
[14] [13] applied to [1].
[15] the natural number literal 0.
[16] [14] applied to [15].
[17] the constant instOfNatNat.
[18] [17] applied to [15].
[19] [16] applied to [18].
[20] [12] applied to [19].
[21] the variable bound 0 binders out (0 = nearest).
[22] [20] applied to [21].
[23] [20] applied to [22].
[24] [3] applied to [23].
[25] [24] applied to [21].
[26] for every explicit argument "n" of type [1], the type [25].
The type (statement) of uses_hidden is [26].
[27] the constant Eq.mpr at universe levels (0).
[28] [27] applied to [25].
[29] [3] applied to [22].
[30] [29] applied to [21].
[31] [28] applied to [30].
[32] the constant id at universe levels (0).
[33] the universe Sort 0.
[34] [2] applied to [33].
[35] [34] applied to [25].
[36] [35] applied to [30].
[37] [32] applied to [36].
[38] the constant congrArg at universe levels (1, 1).
[39] [38] applied to [1].
[40] [39] applied to [33].
[41] [40] applied to [23].
[42] [41] applied to [22].
[43] [3] applied to [21].
[44] the variable bound 1 binders out (0 = nearest).
[45] [43] applied to [44].
[46] the function of one explicit argument "_a" of type [1], returning [45].
[47] [42] applied to [46].
[48] the constant _private.Basics.0.hidden.
[49] [48] applied to [22].
[50] [47] applied to [49].
[51] [37] applied to [50].
[52] [31] applied to [51].
[53] [27] applied to [30].
[54] [43] applied to [21].
[55] [53] applied to [54].
[56] [34] applied to [30].
[57] [56] applied to [54].
[58] [32] applied to [57].
[59] [40] applied to [22].
[60] [59] applied to [21].
[61] [60] applied to [46].
[62] [48] applied to [21].
[63] [61] applied to [62].
[64] [58] applied to [63].
[65] [55] applied to [64].
[66] the constant Eq.refl at universe levels (1).
[67] [66] applied to [1].
[68] [67] applied to [21].
[69] [65] applied to [68].
[70] [52] applied to [69].
[71] the function of one explicit argument "n" of type [1], returning [70].
The value (proof or definition) of uses_hidden is [71].
```

## Declaration `half`

Axioms used: none.

```text
[1] the constant Nat.
[2] for every explicit argument "n" of type [1], the type [1].
The type (statement) of half is [2].
[3] the constant Nat.brecOn at universe levels (1).
[4] the function of one explicit argument "x" of type [1], returning [1].
[5] [3] applied to [4].
[6] the variable bound 0 binders out (0 = nearest).
[7] [5] applied to [6].
[8] the constant half._f.
[9] [7] applied to [8].
[10] the function of one explicit argument "x._@.Basics.1294952987._hygCtx._hyg.5" of type [1], returning [9].
The value (proof or definition) of half is [10].
```

## Declaration `sub_truncates`

Axioms used: none.

```text
[1] the constant Eq at universe levels (1).
[2] the constant Nat.
[3] [1] applied to [2].
[4] the constant HSub.hSub at universe levels (0, 0, 0).
[5] [4] applied to [2].
[6] [5] applied to [2].
[7] [6] applied to [2].
[8] the constant instHSub at universe levels (0).
[9] [8] applied to [2].
[10] the constant instSubNat.
[11] [9] applied to [10].
[12] [7] applied to [11].
[13] the constant OfNat.ofNat at universe levels (0).
[14] [13] applied to [2].
[15] the natural number literal 2.
[16] [14] applied to [15].
[17] the constant instOfNatNat.
[18] [17] applied to [15].
[19] [16] applied to [18].
[20] [12] applied to [19].
[21] the natural number literal 5.
[22] [14] applied to [21].
[23] [17] applied to [21].
[24] [22] applied to [23].
[25] [20] applied to [24].
[26] [3] applied to [25].
[27] the natural number literal 0.
[28] [14] applied to [27].
[29] [17] applied to [27].
[30] [28] applied to [29].
[31] [26] applied to [30].
The type (statement) of sub_truncates is [31].
[32] the constant rfl at universe levels (1).
[33] [32] applied to [2].
[34] [33] applied to [25].
The value (proof or definition) of sub_truncates is [34].
```

## Declaration `Tree.mirror_mirror`

Axioms used: propext.

```text
[1] the constant Tree.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the constant Tree.mirror.
[5] the variable bound 0 binders out (0 = nearest).
[6] [4] applied to [5].
[7] [4] applied to [6].
[8] [3] applied to [7].
[9] [8] applied to [5].
[10] for every explicit argument "t" of type [1], the type [9].
The type (statement) of Tree.mirror_mirror is [10].
[11] the constant Tree.rec at universe levels (0).
[12] the function of one explicit argument "t" of type [1], returning [9].
[13] [11] applied to [12].
[14] the constant Eq.refl at universe levels (1).
[15] [14] applied to [1].
[16] the constant Tree.leaf.
[17] [4] applied to [16].
[18] [4] applied to [17].
[19] [15] applied to [18].
[20] [13] applied to [19].
[21] the constant Nat.
[22] the variable bound 2 binders out (0 = nearest).
[23] [4] applied to [22].
[24] [4] applied to [23].
[25] [3] applied to [24].
[26] [25] applied to [22].
[27] the variable bound 1 binders out (0 = nearest).
[28] [4] applied to [27].
[29] [4] applied to [28].
[30] [3] applied to [29].
[31] [30] applied to [27].
[32] the constant of_eq_true.
[33] the constant Tree.node.
[34] the variable bound 4 binders out (0 = nearest).
[35] [33] applied to [34].
[36] the variable bound 3 binders out (0 = nearest).
[37] [35] applied to [36].
[38] [37] applied to [22].
[39] [4] applied to [38].
[40] [4] applied to [39].
[41] [3] applied to [40].
[42] [41] applied to [38].
[43] [32] applied to [42].
[44] the constant Eq.trans at universe levels (1).
[45] the universe Sort 0.
[46] [44] applied to [45].
[47] [46] applied to [42].
[48] [3] applied to [38].
[49] [48] applied to [38].
[50] [47] applied to [49].
[51] the constant True.
[52] [50] applied to [51].
[53] the constant congrFun' at universe levels (1, 1).
[54] [53] applied to [1].
[55] [54] applied to [45].
[56] [55] applied to [41].
[57] [56] applied to [48].
[58] the constant congrArg at universe levels (1, 1).
[59] [58] applied to [1].
[60] for every explicit argument "a._@._internal._hyg.0" of type [1], the type [45].
[61] [59] applied to [60].
[62] [61] applied to [40].
[63] [62] applied to [38].
[64] [63] applied to [3].
[65] [44] applied to [1].
[66] [33] applied to [23].
[67] [66] applied to [36].
[68] [4] applied to [34].
[69] [67] applied to [68].
[70] [4] applied to [69].
[71] [65] applied to [70].
[72] [4] applied to [68].
[73] [33] applied to [72].
[74] [73] applied to [36].
[75] [74] applied to [24].
[76] [71] applied to [75].
[77] [76] applied to [38].
[78] the constant Tree.mirror.eq_2.
[79] [78] applied to [23].
[80] [79] applied to [36].
[81] [80] applied to [68].
[82] [77] applied to [81].
[83] the constant congr at universe levels (1, 1).
[84] [83] applied to [1].
[85] [84] applied to [1].
[86] [85] applied to [74].
[87] [86] applied to [37].
[88] [87] applied to [24].
[89] [88] applied to [22].
[90] [53] applied to [21].
[91] for every explicit argument "r" of type [1], the type [1].
[92] [90] applied to [91].
[93] [92] applied to [73].
[94] [93] applied to [35].
[95] for every explicit argument "value" of type [21], the type [91].
[96] [59] applied to [95].
[97] [96] applied to [72].
[98] [97] applied to [34].
[99] [98] applied to [33].
[100] [99] applied to [27].
[101] [94] applied to [100].
[102] [101] applied to [36].
[103] [89] applied to [102].
[104] [103] applied to [5].
[105] [82] applied to [104].
[106] [64] applied to [105].
[107] [57] applied to [106].
[108] [107] applied to [38].
[109] [52] applied to [108].
[110] the constant eq_self at universe levels (1).
[111] [110] applied to [1].
[112] [111] applied to [38].
[113] [109] applied to [112].
[114] [43] applied to [113].
[115] the function of one explicit argument "ihr" of type [31], returning [114].
[116] the function of one explicit argument "ihl" of type [26], returning [115].
[117] the function of one explicit argument "r" of type [1], returning [116].
[118] the function of one explicit argument "v" of type [21], returning [117].
[119] the function of one explicit argument "l" of type [1], returning [118].
[120] [20] applied to [119].
[121] [120] applied to [5].
[122] the function of one explicit argument "t" of type [1], returning [121].
The value (proof or definition) of Tree.mirror_mirror is [122].
```

## Declaration `Pt`

Axioms used: none.

```text
[1] the universe Sort 1.
The type (statement) of Pt is [1].
```

## Declaration `Point`

Axioms used: Point.

```text
[1] the universe Sort 1.
The type (statement) of Point is [1].
```

## Declaration `origin`

Axioms used: Point, origin.

```text
[1] the constant Point.
The type (statement) of origin is [1].
```

## Declaration `uses_sorry`

**WARNING: NOT PROVED.** This depends on `sorry`.

Axioms used: sorryAx.

```text
[1] the constant Nat.
[2] the constant LT.lt at universe levels (0).
[3] [2] applied to [1].
[4] the constant instLTNat.
[5] [3] applied to [4].
[6] the variable bound 0 binders out (0 = nearest).
[7] [5] applied to [6].
[8] [7] applied to [6].
[9] for every explicit argument "n" of type [1], the type [8].
The type (statement) of uses_sorry is [9].
[10] the constant sorryAx at universe levels (0).
[11] the constant Lean.Name.
[12] the variable bound 1 binders out (0 = nearest).
[13] [5] applied to [12].
[14] [13] applied to [12].
[15] for every explicit argument "tag" of type [11], the type [14].
[16] [10] applied to [15].
[17] the constant Bool.false.
[18] [16] applied to [17].
[19] the constant Lean.Name.num.
[20] the constant Lean.Name.str.
[21] the constant Lean.Name.anonymous.
[22] [20] applied to [21].
[23] the string literal "Basics".
[24] [22] applied to [23].
[25] [19] applied to [24].
[26] the constant OfNat.ofNat at universe levels (0).
[27] [26] applied to [1].
[28] the natural number literal 13.
[29] [27] applied to [28].
[30] the constant instOfNatNat.
[31] [30] applied to [28].
[32] [29] applied to [31].
[33] [25] applied to [32].
[34] [19] applied to [33].
[35] the natural number literal 40.
[36] [27] applied to [35].
[37] [30] applied to [35].
[38] [36] applied to [37].
[39] [34] applied to [38].
[40] [19] applied to [39].
[41] [40] applied to [32].
[42] [19] applied to [41].
[43] the natural number literal 45.
[44] [27] applied to [43].
[45] [30] applied to [43].
[46] [44] applied to [45].
[47] [42] applied to [46].
[48] [19] applied to [47].
[49] [48] applied to [38].
[50] [19] applied to [49].
[51] [50] applied to [46].
[52] [20] applied to [51].
[53] the string literal "_sorry".
[54] [52] applied to [53].
[55] [20] applied to [54].
[56] the string literal "_@".
[57] [55] applied to [56].
[58] [20] applied to [57].
[59] [58] applied to [23].
[60] [19] applied to [59].
[61] the natural number literal 117748877.
[62] [27] applied to [61].
[63] [30] applied to [61].
[64] [62] applied to [63].
[65] [60] applied to [64].
[66] [20] applied to [65].
[67] the string literal "_hygCtx".
[68] [66] applied to [67].
[69] [20] applied to [68].
[70] the string literal "_hyg".
[71] [69] applied to [70].
[72] [19] applied to [71].
[73] the natural number literal 9.
[74] [27] applied to [73].
[75] [30] applied to [73].
[76] [74] applied to [75].
[77] [72] applied to [76].
[78] [18] applied to [77].
[79] the function of one explicit argument "n" of type [1], returning [78].
The value (proof or definition) of uses_sorry is [79].
```

## Declaration `Tree.leaf`

Axioms used: none.

```text
[1] the constant Tree.
The type (statement) of Tree.leaf is [1].
```

## Declaration `Tree.node`

Axioms used: none.

```text
[1] the constant Tree.
[2] the constant Nat.
[3] for every explicit argument "r" of type [1], the type [1].
[4] for every explicit argument "value" of type [2], the type [3].
[5] for every explicit argument "l" of type [1], the type [4].
The type (statement) of Tree.node is [5].
```

## Declaration `Tree.mirror._f`

Axioms used: none.

```text
[1] the constant Tree.
[2] the constant Tree.below at universe levels (1).
[3] the function of one explicit argument "x._@.Basics.667619993._hygCtx._hyg.5" of type [1], returning [1].
[4] [2] applied to [3].
[5] the variable bound 0 binders out (0 = nearest).
[6] [4] applied to [5].
[7] for every explicit argument "f" of type [6], the type [1].
[8] for every explicit argument "x._@.Basics.667619993._hygCtx._hyg.5" of type [1], the type [7].
The type (statement) of Tree.mirror._f is [8].
[9] the constant Tree.mirror.match_1 at universe levels (1).
[10] the function of one explicit argument "x._@.Basics.667619993._hygCtx.5.Basics.667619993._hygCtx._hyg.16" of type [1], returning [7].
[11] [9] applied to [10].
[12] the variable bound 1 binders out (0 = nearest).
[13] [11] applied to [12].
[14] the constant Unit.
[15] the constant Tree.leaf.
[16] [4] applied to [15].
[17] the function of one explicit argument "x._@.Basics.667619993._hygCtx._hyg.37" of type [16], returning [15].
[18] the function of one explicit argument "_" of type [14], returning [17].
[19] [13] applied to [18].
[20] the constant Nat.
[21] the constant Tree.node.
[22] the variable bound 2 binders out (0 = nearest).
[23] [21] applied to [22].
[24] [23] applied to [12].
[25] [24] applied to [5].
[26] [4] applied to [25].
[27] field number 1 (counting from 0) of the PProd structure [5].
[28] field number 0 (counting from 0) of the PProd structure [27].
[29] [21] applied to [28].
[30] [29] applied to [22].
[31] field number 0 (counting from 0) of the PProd structure [5].
[32] field number 0 (counting from 0) of the PProd structure [31].
[33] [30] applied to [32].
[34] the function of one explicit argument "x._@.Basics.667619993._hygCtx._hyg.37" of type [26], returning [33].
[35] the function of one explicit argument "r" of type [1], returning [34].
[36] the function of one explicit argument "v" of type [20], returning [35].
[37] the function of one explicit argument "l" of type [1], returning [36].
[38] [19] applied to [37].
[39] [38] applied to [5].
[40] the function of one explicit argument "f" of type [6], returning [39].
[41] the function of one explicit argument "x._@.Basics.667619993._hygCtx._hyg.5" of type [1], returning [40].
The value (proof or definition) of Tree.mirror._f is [41].
```

## Declaration `half._f`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Nat.below at universe levels (1).
[3] the function of one explicit argument "x" of type [1], returning [1].
[4] [2] applied to [3].
[5] the variable bound 0 binders out (0 = nearest).
[6] [4] applied to [5].
[7] for every explicit argument "f" of type [6], the type [1].
[8] for every explicit argument "x._@.Basics.1294952987._hygCtx._hyg.5" of type [1], the type [7].
The type (statement) of half._f is [8].
[9] the constant half.match_1 at universe levels (1).
[10] the function of one explicit argument "x._@.Basics.1294952987._hygCtx.5.Basics.1294952987._hygCtx._hyg.16" of type [1], returning [7].
[11] [9] applied to [10].
[12] the variable bound 1 binders out (0 = nearest).
[13] [11] applied to [12].
[14] the constant Unit.
[15] the constant OfNat.ofNat at universe levels (0).
[16] [15] applied to [1].
[17] the natural number literal 0.
[18] [16] applied to [17].
[19] the constant instOfNatNat.
[20] [19] applied to [17].
[21] [18] applied to [20].
[22] [4] applied to [21].
[23] the function of one explicit argument "x._@.Basics.1294952987._hygCtx._hyg.41" of type [22], returning [21].
[24] the function of one explicit argument "_" of type [14], returning [23].
[25] [13] applied to [24].
[26] the natural number literal 1.
[27] [16] applied to [26].
[28] [19] applied to [26].
[29] [27] applied to [28].
[30] [4] applied to [29].
[31] the function of one explicit argument "x._@.Basics.1294952987._hygCtx._hyg.41" of type [30], returning [21].
[32] the function of one explicit argument "_" of type [14], returning [31].
[33] [25] applied to [32].
[34] the constant Nat.succ.
[35] [34] applied to [5].
[36] [34] applied to [35].
[37] [4] applied to [36].
[38] the constant HAdd.hAdd at universe levels (0, 0, 0).
[39] [38] applied to [1].
[40] [39] applied to [1].
[41] [40] applied to [1].
[42] the constant instHAdd at universe levels (0).
[43] [42] applied to [1].
[44] the constant instAddNat.
[45] [43] applied to [44].
[46] [41] applied to [45].
[47] field number 1 (counting from 0) of the PProd structure [5].
[48] field number 0 (counting from 0) of the PProd structure [47].
[49] [46] applied to [48].
[50] [49] applied to [29].
[51] the function of one explicit argument "x._@.Basics.1294952987._hygCtx._hyg.41" of type [37], returning [50].
[52] the function of one explicit argument "n" of type [1], returning [51].
[53] [33] applied to [52].
[54] [53] applied to [5].
[55] the function of one explicit argument "f" of type [6], returning [54].
[56] the function of one explicit argument "x._@.Basics.1294952987._hygCtx._hyg.5" of type [1], returning [55].
The value (proof or definition) of half._f is [56].
```

## Declaration `Pt.mk`

Axioms used: none.

```text
[1] the constant Int.
[2] the constant Pt.
[3] for every explicit argument "y" of type [1], the type [2].
[4] for every explicit argument "x" of type [1], the type [3].
The type (statement) of Pt.mk is [4].
```

## Declaration `Tree.mirror.match_1`

Axioms used: none.

Universe parameters: u_1.

```text
[1] the constant Tree.
[2] the universe Sort u_1.
[3] for every explicit argument "x._@.Basics.667619993._hygCtx.5.Basics.667619993._hygCtx._hyg.16" of type [1], the type [2].
[4] the constant Unit.
[5] the variable bound 2 binders out (0 = nearest).
[6] the constant Tree.leaf.
[7] [5] applied to [6].
[8] for every explicit argument "_" of type [4], the type [7].
[9] the constant Nat.
[10] the variable bound 5 binders out (0 = nearest).
[11] the constant Tree.node.
[12] [11] applied to [5].
[13] the variable bound 1 binders out (0 = nearest).
[14] [12] applied to [13].
[15] the variable bound 0 binders out (0 = nearest).
[16] [14] applied to [15].
[17] [10] applied to [16].
[18] for every explicit argument "r" of type [1], the type [17].
[19] for every explicit argument "value" of type [9], the type [18].
[20] for every explicit argument "l" of type [1], the type [19].
[21] the variable bound 3 binders out (0 = nearest).
[22] [21] applied to [5].
[23] for every explicit argument "node" of type [20], the type [22].
[24] for every explicit argument "h_1" of type [8], the type [23].
[25] for every explicit argument "x._@.Basics.667619993._hygCtx.5.Basics.667619993._hygCtx._hyg.16" of type [1], the type [24].
[26] for every explicit argument "motive" of type [3], the type [25].
The type (statement) of Tree.mirror.match_1 is [26].
[27] the constant Tree.casesOn at universe levels (u_1).
[28] the variable bound 4 binders out (0 = nearest).
[29] [28] applied to [15].
[30] the function of one explicit argument "x" of type [1], returning [29].
[31] [27] applied to [30].
[32] [31] applied to [5].
[33] the constant Unit.unit.
[34] [13] applied to [33].
[35] [32] applied to [34].
[36] [22] applied to [13].
[37] [36] applied to [15].
[38] the function of one explicit argument "r._@.Basics.667619993._hygCtx._hyg.36" of type [1], returning [37].
[39] the function of one explicit argument "value._@.Basics.667619993._hygCtx._hyg.35" of type [9], returning [38].
[40] the function of one explicit argument "l._@.Basics.667619993._hygCtx._hyg.34" of type [1], returning [39].
[41] [35] applied to [40].
[42] the function of one explicit argument "h_2" of type [20], returning [41].
[43] the function of one explicit argument "h_1" of type [8], returning [42].
[44] the function of one explicit argument "x._@.Basics.667619993._hygCtx.5.Basics.667619993._hygCtx._hyg.16" of type [1], returning [43].
[45] the function of one explicit argument "motive" of type [3], returning [44].
The value (proof or definition) of Tree.mirror.match_1 is [45].
```

## Declaration `half.match_1`

Axioms used: none.

Universe parameters: u_1.

```text
[1] the constant Nat.
[2] the universe Sort u_1.
[3] for every explicit argument "x._@.Init.Prelude.342371235._hygCtx.10.Init.Prelude.342371235._hygCtx._hyg.31" of type [1], the type [2].
[4] the constant Unit.
[5] the variable bound 2 binders out (0 = nearest).
[6] the constant OfNat.ofNat at universe levels (0).
[7] [6] applied to [1].
[8] the natural number literal 0.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [5] applied to [12].
[14] for every explicit argument "_" of type [4], the type [13].
[15] the variable bound 3 binders out (0 = nearest).
[16] the natural number literal 1.
[17] [7] applied to [16].
[18] [10] applied to [16].
[19] [17] applied to [18].
[20] [15] applied to [19].
[21] for every explicit argument "_" of type [4], the type [20].
[22] the variable bound 4 binders out (0 = nearest).
[23] the constant Nat.succ.
[24] the variable bound 0 binders out (0 = nearest).
[25] [23] applied to [24].
[26] [23] applied to [25].
[27] [22] applied to [26].
[28] for every explicit argument "n" of type [1], the type [27].
[29] [22] applied to [15].
[30] for every explicit argument "h_3" of type [28], the type [29].
[31] for every explicit argument "h_2" of type [21], the type [30].
[32] for every explicit argument "h_1" of type [14], the type [31].
[33] for every explicit argument "x._@.Basics.1294952987._hygCtx.5.Basics.1294952987._hygCtx._hyg.16" of type [1], the type [32].
[34] for every explicit argument "motive" of type [3], the type [33].
The type (statement) of half.match_1 is [34].
[35] the constant Nat.casesOn at universe levels (u_1).
[36] the variable bound 5 binders out (0 = nearest).
[37] [36] applied to [24].
[38] the function of one explicit argument "x" of type [1], returning [37].
[39] [35] applied to [38].
[40] [39] applied to [15].
[41] the constant Unit.unit.
[42] [5] applied to [41].
[43] [40] applied to [42].
[44] the variable bound 6 binders out (0 = nearest).
[45] [44] applied to [25].
[46] the function of one explicit argument "x" of type [1], returning [45].
[47] [35] applied to [46].
[48] [47] applied to [24].
[49] [48] applied to [42].
[50] [5] applied to [24].
[51] the function of one explicit argument "n._@.Basics.1294952987._hygCtx._hyg.40" of type [1], returning [50].
[52] [49] applied to [51].
[53] the function of one explicit argument "n._@.Basics.1294952987._hygCtx._hyg.39" of type [1], returning [52].
[54] [43] applied to [53].
[55] the function of one explicit argument "h_3" of type [28], returning [54].
[56] the function of one explicit argument "h_2" of type [21], returning [55].
[57] the function of one explicit argument "h_1" of type [14], returning [56].
[58] the function of one explicit argument "x._@.Basics.1294952987._hygCtx.5.Basics.1294952987._hygCtx._hyg.16" of type [1], returning [57].
[59] the function of one explicit argument "motive" of type [3], returning [58].
The value (proof or definition) of half.match_1 is [59].
```

