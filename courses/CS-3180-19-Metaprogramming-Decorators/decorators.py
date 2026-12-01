

# @decorator_name
# def my_function(a, b):
#     print(f"a={a}, b={b}")
#     return a + b




# print(add(1, 2, 3))
# print(add(1, 2, 3, 4, 5))

def with_logging(func):
    def wrapper(*args, **kwargs):
        print("Begin code execution")
        res = func(*args, **kwargs)
        print("End code execution")
        return res
    
    return wrapper

@with_logging
def add(a, b):
    return a + b

value = add(5, 6)
print(value)


@with_logging
def greet():
    print("Hello world!")

# def add(*args):
#     sum = 0
#     for value in args:
#         sum += value

#     return sum
# calls wrapper() instead of greet()
# greet()


def display_profile(**kwargs):
    for key, value in kwargs.items():
        print(f"{key}: {value}")

display_profile(
    username="Reese Hatfield", 
    email="reese.hatfield@wright.edu", 
    uid="0101010101"
)


cache = {}

def memoizer(func):
    global cache

    def memoized_fn(value):
        try:
            result = cache[value]
        except KeyError:
            result = func(value)
            cache[value] = result

        return result 

    return memoized_fn

# @memoizer
def fibonacci(value):
    if value <= 1:
        return 1

    return fibonacci(value - 1) + fibonacci(value - 2)

for i in range(50):
    print(fibonacci(i))
    