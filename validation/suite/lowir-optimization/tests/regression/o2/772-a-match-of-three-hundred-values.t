declare function @unknown() -> void

function @kind_of(%key : u32) -> u32 {
  block ^entry:
    jump ^test_0

  block ^test_0:
    %is_0 = cmp eq u32 %key, 0
    branch %is_0, ^kind_0, ^test_1

  block ^test_1:
    %is_1 = cmp eq u32 %key, 1
    branch %is_1, ^kind_7, ^test_2

  block ^test_2:
    %is_2 = cmp eq u32 %key, 2
    branch %is_2, ^kind_1, ^test_3

  block ^test_3:
    %is_3 = cmp eq u32 %key, 3
    branch %is_3, ^kind_8, ^test_4

  block ^test_4:
    %is_4 = cmp eq u32 %key, 4
    branch %is_4, ^kind_2, ^test_5

  block ^test_5:
    %is_5 = cmp eq u32 %key, 5
    branch %is_5, ^kind_9, ^test_6

  block ^test_6:
    %is_6 = cmp eq u32 %key, 6
    branch %is_6, ^kind_3, ^test_7

  block ^test_7:
    %is_7 = cmp eq u32 %key, 7
    branch %is_7, ^kind_10, ^test_8

  block ^test_8:
    %is_8 = cmp eq u32 %key, 8
    branch %is_8, ^kind_4, ^test_9

  block ^test_9:
    %is_9 = cmp eq u32 %key, 9
    branch %is_9, ^kind_11, ^test_10

  block ^test_10:
    %is_10 = cmp eq u32 %key, 10
    branch %is_10, ^kind_5, ^test_11

  block ^test_11:
    %is_11 = cmp eq u32 %key, 11
    branch %is_11, ^kind_12, ^test_12

  block ^test_12:
    %is_12 = cmp eq u32 %key, 12
    branch %is_12, ^kind_6, ^test_13

  block ^test_13:
    %is_13 = cmp eq u32 %key, 13
    branch %is_13, ^kind_0, ^test_14

  block ^test_14:
    %is_14 = cmp eq u32 %key, 14
    branch %is_14, ^kind_7, ^test_15

  block ^test_15:
    %is_15 = cmp eq u32 %key, 15
    branch %is_15, ^kind_1, ^test_16

  block ^test_16:
    %is_16 = cmp eq u32 %key, 16
    branch %is_16, ^kind_8, ^test_17

  block ^test_17:
    %is_17 = cmp eq u32 %key, 17
    branch %is_17, ^kind_2, ^test_18

  block ^test_18:
    %is_18 = cmp eq u32 %key, 18
    branch %is_18, ^kind_9, ^test_19

  block ^test_19:
    %is_19 = cmp eq u32 %key, 19
    branch %is_19, ^kind_3, ^test_20

  block ^test_20:
    %is_20 = cmp eq u32 %key, 20
    branch %is_20, ^kind_10, ^test_21

  block ^test_21:
    %is_21 = cmp eq u32 %key, 21
    branch %is_21, ^kind_4, ^test_22

  block ^test_22:
    %is_22 = cmp eq u32 %key, 22
    branch %is_22, ^kind_11, ^test_23

  block ^test_23:
    %is_23 = cmp eq u32 %key, 23
    branch %is_23, ^kind_5, ^test_24

  block ^test_24:
    %is_24 = cmp eq u32 %key, 24
    branch %is_24, ^kind_12, ^test_25

  block ^test_25:
    %is_25 = cmp eq u32 %key, 25
    branch %is_25, ^kind_6, ^test_26

  block ^test_26:
    %is_26 = cmp eq u32 %key, 26
    branch %is_26, ^kind_0, ^test_27

  block ^test_27:
    %is_27 = cmp eq u32 %key, 27
    branch %is_27, ^kind_7, ^test_28

  block ^test_28:
    %is_28 = cmp eq u32 %key, 28
    branch %is_28, ^kind_1, ^test_29

  block ^test_29:
    %is_29 = cmp eq u32 %key, 29
    branch %is_29, ^kind_8, ^test_30

  block ^test_30:
    %is_30 = cmp eq u32 %key, 30
    branch %is_30, ^kind_2, ^test_31

  block ^test_31:
    %is_31 = cmp eq u32 %key, 31
    branch %is_31, ^kind_9, ^test_32

  block ^test_32:
    %is_32 = cmp eq u32 %key, 32
    branch %is_32, ^kind_3, ^test_33

  block ^test_33:
    %is_33 = cmp eq u32 %key, 33
    branch %is_33, ^kind_10, ^test_34

  block ^test_34:
    %is_34 = cmp eq u32 %key, 34
    branch %is_34, ^kind_4, ^test_35

  block ^test_35:
    %is_35 = cmp eq u32 %key, 35
    branch %is_35, ^kind_11, ^test_36

  block ^test_36:
    %is_36 = cmp eq u32 %key, 36
    branch %is_36, ^kind_5, ^test_37

  block ^test_37:
    %is_37 = cmp eq u32 %key, 37
    branch %is_37, ^kind_12, ^test_38

  block ^test_38:
    %is_38 = cmp eq u32 %key, 38
    branch %is_38, ^kind_6, ^test_39

  block ^test_39:
    %is_39 = cmp eq u32 %key, 39
    branch %is_39, ^kind_0, ^test_40

  block ^test_40:
    %is_40 = cmp eq u32 %key, 40
    branch %is_40, ^kind_7, ^test_41

  block ^test_41:
    %is_41 = cmp eq u32 %key, 41
    branch %is_41, ^kind_1, ^test_42

  block ^test_42:
    %is_42 = cmp eq u32 %key, 42
    branch %is_42, ^kind_8, ^test_43

  block ^test_43:
    %is_43 = cmp eq u32 %key, 43
    branch %is_43, ^kind_2, ^test_44

  block ^test_44:
    %is_44 = cmp eq u32 %key, 44
    branch %is_44, ^kind_9, ^test_45

  block ^test_45:
    %is_45 = cmp eq u32 %key, 45
    branch %is_45, ^kind_3, ^test_46

  block ^test_46:
    %is_46 = cmp eq u32 %key, 46
    branch %is_46, ^kind_10, ^test_47

  block ^test_47:
    %is_47 = cmp eq u32 %key, 47
    branch %is_47, ^kind_4, ^test_48

  block ^test_48:
    %is_48 = cmp eq u32 %key, 48
    branch %is_48, ^kind_11, ^test_49

  block ^test_49:
    %is_49 = cmp eq u32 %key, 49
    branch %is_49, ^kind_5, ^test_50

  block ^test_50:
    %is_50 = cmp eq u32 %key, 50
    branch %is_50, ^kind_12, ^test_51

  block ^test_51:
    %is_51 = cmp eq u32 %key, 51
    branch %is_51, ^kind_6, ^test_52

  block ^test_52:
    %is_52 = cmp eq u32 %key, 52
    branch %is_52, ^kind_0, ^test_53

  block ^test_53:
    %is_53 = cmp eq u32 %key, 53
    branch %is_53, ^kind_7, ^test_54

  block ^test_54:
    %is_54 = cmp eq u32 %key, 54
    branch %is_54, ^kind_1, ^test_55

  block ^test_55:
    %is_55 = cmp eq u32 %key, 55
    branch %is_55, ^kind_8, ^test_56

  block ^test_56:
    %is_56 = cmp eq u32 %key, 56
    branch %is_56, ^kind_2, ^test_57

  block ^test_57:
    %is_57 = cmp eq u32 %key, 57
    branch %is_57, ^kind_9, ^test_58

  block ^test_58:
    %is_58 = cmp eq u32 %key, 58
    branch %is_58, ^kind_3, ^test_59

  block ^test_59:
    %is_59 = cmp eq u32 %key, 59
    branch %is_59, ^kind_10, ^test_60

  block ^test_60:
    %is_60 = cmp eq u32 %key, 60
    branch %is_60, ^kind_4, ^test_61

  block ^test_61:
    %is_61 = cmp eq u32 %key, 61
    branch %is_61, ^kind_11, ^test_62

  block ^test_62:
    %is_62 = cmp eq u32 %key, 62
    branch %is_62, ^kind_5, ^test_63

  block ^test_63:
    %is_63 = cmp eq u32 %key, 63
    branch %is_63, ^kind_12, ^test_64

  block ^test_64:
    %is_64 = cmp eq u32 %key, 64
    branch %is_64, ^kind_6, ^test_65

  block ^test_65:
    %is_65 = cmp eq u32 %key, 65
    branch %is_65, ^kind_0, ^test_66

  block ^test_66:
    %is_66 = cmp eq u32 %key, 66
    branch %is_66, ^kind_7, ^test_67

  block ^test_67:
    %is_67 = cmp eq u32 %key, 67
    branch %is_67, ^kind_1, ^test_68

  block ^test_68:
    %is_68 = cmp eq u32 %key, 68
    branch %is_68, ^kind_8, ^test_69

  block ^test_69:
    %is_69 = cmp eq u32 %key, 69
    branch %is_69, ^kind_2, ^test_70

  block ^test_70:
    %is_70 = cmp eq u32 %key, 70
    branch %is_70, ^kind_9, ^test_71

  block ^test_71:
    %is_71 = cmp eq u32 %key, 71
    branch %is_71, ^kind_3, ^test_72

  block ^test_72:
    %is_72 = cmp eq u32 %key, 72
    branch %is_72, ^kind_10, ^test_73

  block ^test_73:
    %is_73 = cmp eq u32 %key, 73
    branch %is_73, ^kind_4, ^test_74

  block ^test_74:
    %is_74 = cmp eq u32 %key, 74
    branch %is_74, ^kind_11, ^test_75

  block ^test_75:
    %is_75 = cmp eq u32 %key, 75
    branch %is_75, ^kind_5, ^test_76

  block ^test_76:
    %is_76 = cmp eq u32 %key, 76
    branch %is_76, ^kind_12, ^test_77

  block ^test_77:
    %is_77 = cmp eq u32 %key, 77
    branch %is_77, ^kind_6, ^test_78

  block ^test_78:
    %is_78 = cmp eq u32 %key, 78
    branch %is_78, ^kind_0, ^test_79

  block ^test_79:
    %is_79 = cmp eq u32 %key, 79
    branch %is_79, ^kind_7, ^test_80

  block ^test_80:
    %is_80 = cmp eq u32 %key, 80
    branch %is_80, ^kind_1, ^test_81

  block ^test_81:
    %is_81 = cmp eq u32 %key, 81
    branch %is_81, ^kind_8, ^test_82

  block ^test_82:
    %is_82 = cmp eq u32 %key, 82
    branch %is_82, ^kind_2, ^test_83

  block ^test_83:
    %is_83 = cmp eq u32 %key, 83
    branch %is_83, ^kind_9, ^test_84

  block ^test_84:
    %is_84 = cmp eq u32 %key, 84
    branch %is_84, ^kind_3, ^test_85

  block ^test_85:
    %is_85 = cmp eq u32 %key, 85
    branch %is_85, ^kind_10, ^test_86

  block ^test_86:
    %is_86 = cmp eq u32 %key, 86
    branch %is_86, ^kind_4, ^test_87

  block ^test_87:
    %is_87 = cmp eq u32 %key, 87
    branch %is_87, ^kind_11, ^test_88

  block ^test_88:
    %is_88 = cmp eq u32 %key, 88
    branch %is_88, ^kind_5, ^test_89

  block ^test_89:
    %is_89 = cmp eq u32 %key, 89
    branch %is_89, ^kind_12, ^test_90

  block ^test_90:
    %is_90 = cmp eq u32 %key, 90
    branch %is_90, ^kind_6, ^test_91

  block ^test_91:
    %is_91 = cmp eq u32 %key, 91
    branch %is_91, ^kind_0, ^test_92

  block ^test_92:
    %is_92 = cmp eq u32 %key, 92
    branch %is_92, ^kind_7, ^test_93

  block ^test_93:
    %is_93 = cmp eq u32 %key, 93
    branch %is_93, ^kind_1, ^test_94

  block ^test_94:
    %is_94 = cmp eq u32 %key, 94
    branch %is_94, ^kind_8, ^test_95

  block ^test_95:
    %is_95 = cmp eq u32 %key, 95
    branch %is_95, ^kind_2, ^test_96

  block ^test_96:
    %is_96 = cmp eq u32 %key, 96
    branch %is_96, ^kind_9, ^test_97

  block ^test_97:
    %is_97 = cmp eq u32 %key, 97
    branch %is_97, ^kind_3, ^test_98

  block ^test_98:
    %is_98 = cmp eq u32 %key, 98
    branch %is_98, ^kind_10, ^test_99

  block ^test_99:
    %is_99 = cmp eq u32 %key, 99
    branch %is_99, ^kind_4, ^test_100

  block ^test_100:
    %is_100 = cmp eq u32 %key, 100
    branch %is_100, ^kind_11, ^test_101

  block ^test_101:
    %is_101 = cmp eq u32 %key, 101
    branch %is_101, ^kind_5, ^test_102

  block ^test_102:
    %is_102 = cmp eq u32 %key, 102
    branch %is_102, ^kind_12, ^test_103

  block ^test_103:
    %is_103 = cmp eq u32 %key, 103
    branch %is_103, ^kind_6, ^test_104

  block ^test_104:
    %is_104 = cmp eq u32 %key, 104
    branch %is_104, ^kind_0, ^test_105

  block ^test_105:
    %is_105 = cmp eq u32 %key, 105
    branch %is_105, ^kind_7, ^test_106

  block ^test_106:
    %is_106 = cmp eq u32 %key, 106
    branch %is_106, ^kind_1, ^test_107

  block ^test_107:
    %is_107 = cmp eq u32 %key, 107
    branch %is_107, ^kind_8, ^test_108

  block ^test_108:
    %is_108 = cmp eq u32 %key, 108
    branch %is_108, ^kind_2, ^test_109

  block ^test_109:
    %is_109 = cmp eq u32 %key, 109
    branch %is_109, ^kind_9, ^test_110

  block ^test_110:
    %is_110 = cmp eq u32 %key, 110
    branch %is_110, ^kind_3, ^test_111

  block ^test_111:
    %is_111 = cmp eq u32 %key, 111
    branch %is_111, ^kind_10, ^test_112

  block ^test_112:
    %is_112 = cmp eq u32 %key, 112
    branch %is_112, ^kind_4, ^test_113

  block ^test_113:
    %is_113 = cmp eq u32 %key, 113
    branch %is_113, ^kind_11, ^test_114

  block ^test_114:
    %is_114 = cmp eq u32 %key, 114
    branch %is_114, ^kind_5, ^test_115

  block ^test_115:
    %is_115 = cmp eq u32 %key, 115
    branch %is_115, ^kind_12, ^test_116

  block ^test_116:
    %is_116 = cmp eq u32 %key, 116
    branch %is_116, ^kind_6, ^test_117

  block ^test_117:
    %is_117 = cmp eq u32 %key, 117
    branch %is_117, ^kind_0, ^test_118

  block ^test_118:
    %is_118 = cmp eq u32 %key, 118
    branch %is_118, ^kind_7, ^test_119

  block ^test_119:
    %is_119 = cmp eq u32 %key, 119
    branch %is_119, ^kind_1, ^test_120

  block ^test_120:
    %is_120 = cmp eq u32 %key, 120
    branch %is_120, ^kind_8, ^test_121

  block ^test_121:
    %is_121 = cmp eq u32 %key, 121
    branch %is_121, ^kind_2, ^test_122

  block ^test_122:
    %is_122 = cmp eq u32 %key, 122
    branch %is_122, ^kind_9, ^test_123

  block ^test_123:
    %is_123 = cmp eq u32 %key, 123
    branch %is_123, ^kind_3, ^test_124

  block ^test_124:
    %is_124 = cmp eq u32 %key, 124
    branch %is_124, ^kind_10, ^test_125

  block ^test_125:
    %is_125 = cmp eq u32 %key, 125
    branch %is_125, ^kind_4, ^test_126

  block ^test_126:
    %is_126 = cmp eq u32 %key, 126
    branch %is_126, ^kind_11, ^test_127

  block ^test_127:
    %is_127 = cmp eq u32 %key, 127
    branch %is_127, ^kind_5, ^test_128

  block ^test_128:
    %is_128 = cmp eq u32 %key, 128
    branch %is_128, ^kind_12, ^test_129

  block ^test_129:
    %is_129 = cmp eq u32 %key, 129
    branch %is_129, ^kind_6, ^test_130

  block ^test_130:
    %is_130 = cmp eq u32 %key, 130
    branch %is_130, ^kind_0, ^test_131

  block ^test_131:
    %is_131 = cmp eq u32 %key, 131
    branch %is_131, ^kind_7, ^test_132

  block ^test_132:
    %is_132 = cmp eq u32 %key, 132
    branch %is_132, ^kind_1, ^test_133

  block ^test_133:
    %is_133 = cmp eq u32 %key, 133
    branch %is_133, ^kind_8, ^test_134

  block ^test_134:
    %is_134 = cmp eq u32 %key, 134
    branch %is_134, ^kind_2, ^test_135

  block ^test_135:
    %is_135 = cmp eq u32 %key, 135
    branch %is_135, ^kind_9, ^test_136

  block ^test_136:
    %is_136 = cmp eq u32 %key, 136
    branch %is_136, ^kind_3, ^test_137

  block ^test_137:
    %is_137 = cmp eq u32 %key, 137
    branch %is_137, ^kind_10, ^test_138

  block ^test_138:
    %is_138 = cmp eq u32 %key, 138
    branch %is_138, ^kind_4, ^test_139

  block ^test_139:
    %is_139 = cmp eq u32 %key, 139
    branch %is_139, ^kind_11, ^test_140

  block ^test_140:
    %is_140 = cmp eq u32 %key, 140
    branch %is_140, ^kind_5, ^test_141

  block ^test_141:
    %is_141 = cmp eq u32 %key, 141
    branch %is_141, ^kind_12, ^test_142

  block ^test_142:
    %is_142 = cmp eq u32 %key, 142
    branch %is_142, ^kind_6, ^test_143

  block ^test_143:
    %is_143 = cmp eq u32 %key, 143
    branch %is_143, ^kind_0, ^test_144

  block ^test_144:
    %is_144 = cmp eq u32 %key, 144
    branch %is_144, ^kind_7, ^test_145

  block ^test_145:
    %is_145 = cmp eq u32 %key, 145
    branch %is_145, ^kind_1, ^test_146

  block ^test_146:
    %is_146 = cmp eq u32 %key, 146
    branch %is_146, ^kind_8, ^test_147

  block ^test_147:
    %is_147 = cmp eq u32 %key, 147
    branch %is_147, ^kind_2, ^test_148

  block ^test_148:
    %is_148 = cmp eq u32 %key, 148
    branch %is_148, ^kind_9, ^test_149

  block ^test_149:
    %is_149 = cmp eq u32 %key, 149
    branch %is_149, ^kind_3, ^test_150

  block ^test_150:
    %is_150 = cmp eq u32 %key, 150
    branch %is_150, ^kind_10, ^test_151

  block ^test_151:
    %is_151 = cmp eq u32 %key, 151
    branch %is_151, ^kind_4, ^test_152

  block ^test_152:
    %is_152 = cmp eq u32 %key, 152
    branch %is_152, ^kind_11, ^test_153

  block ^test_153:
    %is_153 = cmp eq u32 %key, 153
    branch %is_153, ^kind_5, ^test_154

  block ^test_154:
    %is_154 = cmp eq u32 %key, 154
    branch %is_154, ^kind_12, ^test_155

  block ^test_155:
    %is_155 = cmp eq u32 %key, 155
    branch %is_155, ^kind_6, ^test_156

  block ^test_156:
    %is_156 = cmp eq u32 %key, 156
    branch %is_156, ^kind_0, ^test_157

  block ^test_157:
    %is_157 = cmp eq u32 %key, 157
    branch %is_157, ^kind_7, ^test_158

  block ^test_158:
    %is_158 = cmp eq u32 %key, 158
    branch %is_158, ^kind_1, ^test_159

  block ^test_159:
    %is_159 = cmp eq u32 %key, 159
    branch %is_159, ^kind_8, ^test_160

  block ^test_160:
    %is_160 = cmp eq u32 %key, 160
    branch %is_160, ^kind_2, ^test_161

  block ^test_161:
    %is_161 = cmp eq u32 %key, 161
    branch %is_161, ^kind_9, ^test_162

  block ^test_162:
    %is_162 = cmp eq u32 %key, 162
    branch %is_162, ^kind_3, ^test_163

  block ^test_163:
    %is_163 = cmp eq u32 %key, 163
    branch %is_163, ^kind_10, ^test_164

  block ^test_164:
    %is_164 = cmp eq u32 %key, 164
    branch %is_164, ^kind_4, ^test_165

  block ^test_165:
    %is_165 = cmp eq u32 %key, 165
    branch %is_165, ^kind_11, ^test_166

  block ^test_166:
    %is_166 = cmp eq u32 %key, 166
    branch %is_166, ^kind_5, ^test_167

  block ^test_167:
    %is_167 = cmp eq u32 %key, 167
    branch %is_167, ^kind_12, ^test_168

  block ^test_168:
    %is_168 = cmp eq u32 %key, 168
    branch %is_168, ^kind_6, ^test_169

  block ^test_169:
    %is_169 = cmp eq u32 %key, 169
    branch %is_169, ^kind_0, ^test_170

  block ^test_170:
    %is_170 = cmp eq u32 %key, 170
    branch %is_170, ^kind_7, ^test_171

  block ^test_171:
    %is_171 = cmp eq u32 %key, 171
    branch %is_171, ^kind_1, ^test_172

  block ^test_172:
    %is_172 = cmp eq u32 %key, 172
    branch %is_172, ^kind_8, ^test_173

  block ^test_173:
    %is_173 = cmp eq u32 %key, 173
    branch %is_173, ^kind_2, ^test_174

  block ^test_174:
    %is_174 = cmp eq u32 %key, 174
    branch %is_174, ^kind_9, ^test_175

  block ^test_175:
    %is_175 = cmp eq u32 %key, 175
    branch %is_175, ^kind_3, ^test_176

  block ^test_176:
    %is_176 = cmp eq u32 %key, 176
    branch %is_176, ^kind_10, ^test_177

  block ^test_177:
    %is_177 = cmp eq u32 %key, 177
    branch %is_177, ^kind_4, ^test_178

  block ^test_178:
    %is_178 = cmp eq u32 %key, 178
    branch %is_178, ^kind_11, ^test_179

  block ^test_179:
    %is_179 = cmp eq u32 %key, 179
    branch %is_179, ^kind_5, ^test_180

  block ^test_180:
    %is_180 = cmp eq u32 %key, 180
    branch %is_180, ^kind_12, ^test_181

  block ^test_181:
    %is_181 = cmp eq u32 %key, 181
    branch %is_181, ^kind_6, ^test_182

  block ^test_182:
    %is_182 = cmp eq u32 %key, 182
    branch %is_182, ^kind_0, ^test_183

  block ^test_183:
    %is_183 = cmp eq u32 %key, 183
    branch %is_183, ^kind_7, ^test_184

  block ^test_184:
    %is_184 = cmp eq u32 %key, 184
    branch %is_184, ^kind_1, ^test_185

  block ^test_185:
    %is_185 = cmp eq u32 %key, 185
    branch %is_185, ^kind_8, ^test_186

  block ^test_186:
    %is_186 = cmp eq u32 %key, 186
    branch %is_186, ^kind_2, ^test_187

  block ^test_187:
    %is_187 = cmp eq u32 %key, 187
    branch %is_187, ^kind_9, ^test_188

  block ^test_188:
    %is_188 = cmp eq u32 %key, 188
    branch %is_188, ^kind_3, ^test_189

  block ^test_189:
    %is_189 = cmp eq u32 %key, 189
    branch %is_189, ^kind_10, ^test_190

  block ^test_190:
    %is_190 = cmp eq u32 %key, 190
    branch %is_190, ^kind_4, ^test_191

  block ^test_191:
    %is_191 = cmp eq u32 %key, 191
    branch %is_191, ^kind_11, ^test_192

  block ^test_192:
    %is_192 = cmp eq u32 %key, 192
    branch %is_192, ^kind_5, ^test_193

  block ^test_193:
    %is_193 = cmp eq u32 %key, 193
    branch %is_193, ^kind_12, ^test_194

  block ^test_194:
    %is_194 = cmp eq u32 %key, 194
    branch %is_194, ^kind_6, ^test_195

  block ^test_195:
    %is_195 = cmp eq u32 %key, 195
    branch %is_195, ^kind_0, ^test_196

  block ^test_196:
    %is_196 = cmp eq u32 %key, 196
    branch %is_196, ^kind_7, ^test_197

  block ^test_197:
    %is_197 = cmp eq u32 %key, 197
    branch %is_197, ^kind_1, ^test_198

  block ^test_198:
    %is_198 = cmp eq u32 %key, 198
    branch %is_198, ^kind_8, ^test_199

  block ^test_199:
    %is_199 = cmp eq u32 %key, 199
    branch %is_199, ^kind_2, ^test_200

  block ^test_200:
    %is_200 = cmp eq u32 %key, 200
    branch %is_200, ^kind_9, ^test_201

  block ^test_201:
    %is_201 = cmp eq u32 %key, 201
    branch %is_201, ^kind_3, ^test_202

  block ^test_202:
    %is_202 = cmp eq u32 %key, 202
    branch %is_202, ^kind_10, ^test_203

  block ^test_203:
    %is_203 = cmp eq u32 %key, 203
    branch %is_203, ^kind_4, ^test_204

  block ^test_204:
    %is_204 = cmp eq u32 %key, 204
    branch %is_204, ^kind_11, ^test_205

  block ^test_205:
    %is_205 = cmp eq u32 %key, 205
    branch %is_205, ^kind_5, ^test_206

  block ^test_206:
    %is_206 = cmp eq u32 %key, 206
    branch %is_206, ^kind_12, ^test_207

  block ^test_207:
    %is_207 = cmp eq u32 %key, 207
    branch %is_207, ^kind_6, ^test_208

  block ^test_208:
    %is_208 = cmp eq u32 %key, 208
    branch %is_208, ^kind_0, ^test_209

  block ^test_209:
    %is_209 = cmp eq u32 %key, 209
    branch %is_209, ^kind_7, ^test_210

  block ^test_210:
    %is_210 = cmp eq u32 %key, 210
    branch %is_210, ^kind_1, ^test_211

  block ^test_211:
    %is_211 = cmp eq u32 %key, 211
    branch %is_211, ^kind_8, ^test_212

  block ^test_212:
    %is_212 = cmp eq u32 %key, 212
    branch %is_212, ^kind_2, ^test_213

  block ^test_213:
    %is_213 = cmp eq u32 %key, 213
    branch %is_213, ^kind_9, ^test_214

  block ^test_214:
    %is_214 = cmp eq u32 %key, 214
    branch %is_214, ^kind_3, ^test_215

  block ^test_215:
    %is_215 = cmp eq u32 %key, 215
    branch %is_215, ^kind_10, ^test_216

  block ^test_216:
    %is_216 = cmp eq u32 %key, 216
    branch %is_216, ^kind_4, ^test_217

  block ^test_217:
    %is_217 = cmp eq u32 %key, 217
    branch %is_217, ^kind_11, ^test_218

  block ^test_218:
    %is_218 = cmp eq u32 %key, 218
    branch %is_218, ^kind_5, ^test_219

  block ^test_219:
    %is_219 = cmp eq u32 %key, 219
    branch %is_219, ^kind_12, ^test_220

  block ^test_220:
    %is_220 = cmp eq u32 %key, 220
    branch %is_220, ^kind_6, ^test_221

  block ^test_221:
    %is_221 = cmp eq u32 %key, 221
    branch %is_221, ^kind_0, ^test_222

  block ^test_222:
    %is_222 = cmp eq u32 %key, 222
    branch %is_222, ^kind_7, ^test_223

  block ^test_223:
    %is_223 = cmp eq u32 %key, 223
    branch %is_223, ^kind_1, ^test_224

  block ^test_224:
    %is_224 = cmp eq u32 %key, 224
    branch %is_224, ^kind_8, ^test_225

  block ^test_225:
    %is_225 = cmp eq u32 %key, 225
    branch %is_225, ^kind_2, ^test_226

  block ^test_226:
    %is_226 = cmp eq u32 %key, 226
    branch %is_226, ^kind_9, ^test_227

  block ^test_227:
    %is_227 = cmp eq u32 %key, 227
    branch %is_227, ^kind_3, ^test_228

  block ^test_228:
    %is_228 = cmp eq u32 %key, 228
    branch %is_228, ^kind_10, ^test_229

  block ^test_229:
    %is_229 = cmp eq u32 %key, 229
    branch %is_229, ^kind_4, ^test_230

  block ^test_230:
    %is_230 = cmp eq u32 %key, 230
    branch %is_230, ^kind_11, ^test_231

  block ^test_231:
    %is_231 = cmp eq u32 %key, 231
    branch %is_231, ^kind_5, ^test_232

  block ^test_232:
    %is_232 = cmp eq u32 %key, 232
    branch %is_232, ^kind_12, ^test_233

  block ^test_233:
    %is_233 = cmp eq u32 %key, 233
    branch %is_233, ^kind_6, ^test_234

  block ^test_234:
    %is_234 = cmp eq u32 %key, 234
    branch %is_234, ^kind_0, ^test_235

  block ^test_235:
    %is_235 = cmp eq u32 %key, 235
    branch %is_235, ^kind_7, ^test_236

  block ^test_236:
    %is_236 = cmp eq u32 %key, 236
    branch %is_236, ^kind_1, ^test_237

  block ^test_237:
    %is_237 = cmp eq u32 %key, 237
    branch %is_237, ^kind_8, ^test_238

  block ^test_238:
    %is_238 = cmp eq u32 %key, 238
    branch %is_238, ^kind_2, ^test_239

  block ^test_239:
    %is_239 = cmp eq u32 %key, 239
    branch %is_239, ^kind_9, ^test_240

  block ^test_240:
    %is_240 = cmp eq u32 %key, 240
    branch %is_240, ^kind_3, ^test_241

  block ^test_241:
    %is_241 = cmp eq u32 %key, 241
    branch %is_241, ^kind_10, ^test_242

  block ^test_242:
    %is_242 = cmp eq u32 %key, 242
    branch %is_242, ^kind_4, ^test_243

  block ^test_243:
    %is_243 = cmp eq u32 %key, 243
    branch %is_243, ^kind_11, ^test_244

  block ^test_244:
    %is_244 = cmp eq u32 %key, 244
    branch %is_244, ^kind_5, ^test_245

  block ^test_245:
    %is_245 = cmp eq u32 %key, 245
    branch %is_245, ^kind_12, ^test_246

  block ^test_246:
    %is_246 = cmp eq u32 %key, 246
    branch %is_246, ^kind_6, ^test_247

  block ^test_247:
    %is_247 = cmp eq u32 %key, 247
    branch %is_247, ^kind_0, ^test_248

  block ^test_248:
    %is_248 = cmp eq u32 %key, 248
    branch %is_248, ^kind_7, ^test_249

  block ^test_249:
    %is_249 = cmp eq u32 %key, 249
    branch %is_249, ^kind_1, ^test_250

  block ^test_250:
    %is_250 = cmp eq u32 %key, 250
    branch %is_250, ^kind_8, ^test_251

  block ^test_251:
    %is_251 = cmp eq u32 %key, 251
    branch %is_251, ^kind_2, ^test_252

  block ^test_252:
    %is_252 = cmp eq u32 %key, 252
    branch %is_252, ^kind_9, ^test_253

  block ^test_253:
    %is_253 = cmp eq u32 %key, 253
    branch %is_253, ^kind_3, ^test_254

  block ^test_254:
    %is_254 = cmp eq u32 %key, 254
    branch %is_254, ^kind_10, ^test_255

  block ^test_255:
    %is_255 = cmp eq u32 %key, 255
    branch %is_255, ^kind_4, ^test_256

  block ^test_256:
    %is_256 = cmp eq u32 %key, 256
    branch %is_256, ^kind_11, ^test_257

  block ^test_257:
    %is_257 = cmp eq u32 %key, 257
    branch %is_257, ^kind_5, ^test_258

  block ^test_258:
    %is_258 = cmp eq u32 %key, 258
    branch %is_258, ^kind_12, ^test_259

  block ^test_259:
    %is_259 = cmp eq u32 %key, 259
    branch %is_259, ^kind_6, ^test_260

  block ^test_260:
    %is_260 = cmp eq u32 %key, 260
    branch %is_260, ^kind_0, ^test_261

  block ^test_261:
    %is_261 = cmp eq u32 %key, 261
    branch %is_261, ^kind_7, ^test_262

  block ^test_262:
    %is_262 = cmp eq u32 %key, 262
    branch %is_262, ^kind_1, ^test_263

  block ^test_263:
    %is_263 = cmp eq u32 %key, 263
    branch %is_263, ^kind_8, ^test_264

  block ^test_264:
    %is_264 = cmp eq u32 %key, 264
    branch %is_264, ^kind_2, ^test_265

  block ^test_265:
    %is_265 = cmp eq u32 %key, 265
    branch %is_265, ^kind_9, ^test_266

  block ^test_266:
    %is_266 = cmp eq u32 %key, 266
    branch %is_266, ^kind_3, ^test_267

  block ^test_267:
    %is_267 = cmp eq u32 %key, 267
    branch %is_267, ^kind_10, ^test_268

  block ^test_268:
    %is_268 = cmp eq u32 %key, 268
    branch %is_268, ^kind_4, ^test_269

  block ^test_269:
    %is_269 = cmp eq u32 %key, 269
    branch %is_269, ^kind_11, ^test_270

  block ^test_270:
    %is_270 = cmp eq u32 %key, 270
    branch %is_270, ^kind_5, ^test_271

  block ^test_271:
    %is_271 = cmp eq u32 %key, 271
    branch %is_271, ^kind_12, ^test_272

  block ^test_272:
    %is_272 = cmp eq u32 %key, 272
    branch %is_272, ^kind_6, ^test_273

  block ^test_273:
    %is_273 = cmp eq u32 %key, 273
    branch %is_273, ^kind_0, ^test_274

  block ^test_274:
    %is_274 = cmp eq u32 %key, 274
    branch %is_274, ^kind_7, ^test_275

  block ^test_275:
    %is_275 = cmp eq u32 %key, 275
    branch %is_275, ^kind_1, ^test_276

  block ^test_276:
    %is_276 = cmp eq u32 %key, 276
    branch %is_276, ^kind_8, ^test_277

  block ^test_277:
    %is_277 = cmp eq u32 %key, 277
    branch %is_277, ^kind_2, ^test_278

  block ^test_278:
    %is_278 = cmp eq u32 %key, 278
    branch %is_278, ^kind_9, ^test_279

  block ^test_279:
    %is_279 = cmp eq u32 %key, 279
    branch %is_279, ^kind_3, ^test_280

  block ^test_280:
    %is_280 = cmp eq u32 %key, 280
    branch %is_280, ^kind_10, ^test_281

  block ^test_281:
    %is_281 = cmp eq u32 %key, 281
    branch %is_281, ^kind_4, ^test_282

  block ^test_282:
    %is_282 = cmp eq u32 %key, 282
    branch %is_282, ^kind_11, ^test_283

  block ^test_283:
    %is_283 = cmp eq u32 %key, 283
    branch %is_283, ^kind_5, ^test_284

  block ^test_284:
    %is_284 = cmp eq u32 %key, 284
    branch %is_284, ^kind_12, ^test_285

  block ^test_285:
    %is_285 = cmp eq u32 %key, 285
    branch %is_285, ^kind_6, ^test_286

  block ^test_286:
    %is_286 = cmp eq u32 %key, 286
    branch %is_286, ^kind_0, ^test_287

  block ^test_287:
    %is_287 = cmp eq u32 %key, 287
    branch %is_287, ^kind_7, ^test_288

  block ^test_288:
    %is_288 = cmp eq u32 %key, 288
    branch %is_288, ^kind_1, ^test_289

  block ^test_289:
    %is_289 = cmp eq u32 %key, 289
    branch %is_289, ^kind_8, ^test_290

  block ^test_290:
    %is_290 = cmp eq u32 %key, 290
    branch %is_290, ^kind_2, ^test_291

  block ^test_291:
    %is_291 = cmp eq u32 %key, 291
    branch %is_291, ^kind_9, ^test_292

  block ^test_292:
    %is_292 = cmp eq u32 %key, 292
    branch %is_292, ^kind_3, ^test_293

  block ^test_293:
    %is_293 = cmp eq u32 %key, 293
    branch %is_293, ^kind_10, ^test_294

  block ^test_294:
    %is_294 = cmp eq u32 %key, 294
    branch %is_294, ^kind_4, ^test_295

  block ^test_295:
    %is_295 = cmp eq u32 %key, 295
    branch %is_295, ^kind_11, ^test_296

  block ^test_296:
    %is_296 = cmp eq u32 %key, 296
    branch %is_296, ^kind_5, ^test_297

  block ^test_297:
    %is_297 = cmp eq u32 %key, 297
    branch %is_297, ^kind_12, ^test_298

  block ^test_298:
    %is_298 = cmp eq u32 %key, 298
    branch %is_298, ^kind_6, ^test_299

  block ^test_299:
    %is_299 = cmp eq u32 %key, 299
    branch %is_299, ^kind_0, ^none

  block ^kind_0:
    return u32 5

  block ^kind_1:
    return u32 6

  block ^kind_2:
    return u32 9

  block ^kind_3:
    return u32 14

  block ^kind_4:
    return u32 21

  block ^kind_5:
    return u32 30

  block ^kind_6:
    return u32 41

  block ^kind_7:
    return u32 54

  block ^kind_8:
    return u32 69

  block ^kind_9:
    return u32 86

  block ^kind_10:
    return u32 105

  block ^kind_11:
    return u32 126

  block ^kind_12:
    return u32 149

  block ^none:
    call void @unknown()
    return u32 0
}
