# Loops with one address that goes up and one that goes down. A vector of the
# second has its lanes the other way round.
global @from : obj<176x8> = zero
global @to : obj<176x8> = zero

# The last element comes first. Each element is a small object of two numbers,
# which the loop copies as a whole.
function @pairs(%d : ptr, %x : ptr, %left : i64, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %last = binary sub i64 %n, 1
    jump ^body
  block ^body:
    %i = phi i64 [^entry: 0, ^body: %next]
    %m = binary sub i64 %last, %i
    %p = index obj<8x4> %x, %m
    %k = binary add i64 %left, %i
    %o = index obj<8x4> %d, %k
    copyobj 8x4 %p, %o
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, %n
    branch %c, ^body, ^done
  block ^done:
    return void
}

# The store goes down, and the value is changed on its way.
function @words(%d : ptr, %x : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %last = binary sub i64 %n, 1
    jump ^body
  block ^body:
    %i = phi i64 [^entry: 0, ^body: %next]
    %p = index i32 %x, %i
    %v = load i32 %p
    %w = binary add i32 %v, 100
    %m = binary sub i64 %last, %i
    %o = index i32 %d, %m
    store i32 %w, %o
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, %n
    branch %c, ^body, ^done
  block ^done:
    return void
}

# One load up and one down meet in a sum whose order matters.
function @products(%x : ptr, %y : ptr, %n : i64) -> f64 [no_inline=yes] {
  block ^entry:
    %last = binary sub i64 %n, 1
    jump ^body
  block ^body:
    %i = phi i64 [^entry: 0, ^body: %next]
    %s = phi f64 [^entry: 0.0, ^body: %sum]
    %p = index f64 %x, %i
    %a = load f64 %p
    %m = binary sub i64 %last, %i
    %q = index f64 %y, %m
    %b = load f64 %q
    %ab = binary mul f64 %a, %b
    %sum = binary add f64 %s, %ab
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, %n
    branch %c, ^body, ^done
  block ^done:
    return f64 %sum
}

# There is no order for eight short lanes that one shuffle makes.
function @shorts(%d : ptr, %x : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %last = binary sub i64 %n, 1
    jump ^body
  block ^body:
    %i = phi i64 [^entry: 0, ^body: %next]
    %p = index i16 %x, %i
    %v = load i16 %p
    %m = binary sub i64 %last, %i
    %o = index i16 %d, %m
    store i16 %v, %o
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, %n
    branch %c, ^body, ^done
  block ^done:
    return void
}

# from[k] = k * 3 + 1 as words.
function @fill() -> void [no_inline=yes] {
  block ^entry:
    %at = addr @from
    jump ^body
  block ^body:
    %i = phi i64 [^entry: 0, ^body: %next]
    %n = convert trunc i32 i64 %i
    %t = binary mul i32 %n, 3
    %v = binary add i32 %t, 1
    %p = index i32 %at, %i
    store i32 %v, %p
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, 44
    branch %c, ^body, ^done
  block ^done:
    return void
}

# 31 * hash + word over 44 words.
function @hash(%at : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^body
  block ^body:
    %i = phi i64 [^entry: 0, ^body: %next]
    %h = phi i64 [^entry: 7, ^body: %sum]
    %p = index i32 %at, %i
    %v = load u32 %p
    %w = convert zext i64 u32 %v
    %m = binary mul i64 %h, 31
    %sum = binary add i64 %m, %w
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, 44
    branch %c, ^body, ^done
  block ^done:
    return i64 %sum
}

function @fill_doubles() -> void [no_inline=yes] {
  block ^entry:
    %at = addr @from
    jump ^body
  block ^body:
    %i = phi i64 [^entry: 0, ^body: %next]
    %q = binary mul i64 %i, %i
    %q1 = binary add i64 %q, 1
    %f = convert sitofp f64 i64 %q1
    %v = binary div f64 %f, 7.0
    %p = index f64 %at, %i
    store f64 %v, %p
    %next = binary add i64 %i, 1
    %c = cmp ult i64 %next, 22
    branch %c, ^body, ^done
  block ^done:
    return void
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %from = addr @from
    %to = addr @to
    call void @fill()
    zeroinit 176x8 %to
    call void @pairs(%to, %from, 2, 17)
    %h0 = call i64 @hash(%to)
    %c0 = cmp eq i64 %h0, 880242028533655962
    branch %c0, ^case1, ^bad0
  block ^bad0:
    return i32 1
  block ^case1:
    # The ranges are the same, so an element can have changed before it is read.
    call void @fill()
    zeroinit 176x8 %to
    call void @pairs(%from, %from, 0, 21)
    %h1 = call i64 @hash(%from)
    %c1 = cmp eq i64 %h1, 4322538720973128457
    branch %c1, ^case2, ^bad1
  block ^bad1:
    return i32 2
  block ^case2:
    call void @fill()
    zeroinit 176x8 %to
    call void @words(%to, %from, 19)
    %h2 = call i64 @hash(%to)
    %c2 = cmp eq i64 %h2, 4093838461717298887
    branch %c2, ^case3, ^bad2
  block ^bad2:
    return i32 3
  block ^case3:
    # These overlap by all but three words.
    call void @fill()
    zeroinit 176x8 %to
    %from3 = index i32 %from, 3
    call void @words(%from3, %from, 40)
    %h3 = call i64 @hash(%from)
    %c3 = cmp eq i64 %h3, 8808018681940940299
    branch %c3, ^case4, ^bad3
  block ^bad3:
    return i32 4
  block ^case4:
    call void @fill()
    zeroinit 176x8 %to
    call void @shorts(%to, %from, 37)
    %h4 = call i64 @hash(%to)
    %c4 = cmp eq i64 %h4, -1904826891795892693
    branch %c4, ^case5, ^bad4
  block ^bad4:
    return i32 5
  block ^case5:
    # Too few for a vector.
    call void @fill()
    zeroinit 176x8 %to
    call void @pairs(%to, %from, 0, 3)
    %h5 = call i64 @hash(%to)
    %c5 = cmp eq i64 %h5, -6572801381950453968
    branch %c5, ^case6, ^bad5
  block ^bad5:
    return i32 6
  block ^case6:
    call void @fill_doubles()
    %later = index f64 %from, 2
    %s = call f64 @products(%from, %later, 20)
    %cell = addr @to
    store f64 %s, %cell
    %bits = load i64 %cell
    %cs = cmp ne i64 %bits, 4658570271308371507
    %out = select i32 %cs, 7, 0
    return i32 %out
}
