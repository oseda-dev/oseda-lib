import java.awt.*;
import java.lang.reflect.Constructor;
import java.lang.reflect.Field;
import java.lang.reflect.Method;

class Dog {
    public int ageInDogYears = 65;
    private String name;
    private Color color;
    
    public Dog(String name, Color c){
        this.ageInDogYears = 0;
        this.name = name;
        this.color = c;
    }

    // rich people do this right?
    public Dog(Dog other){
        this.ageInDogYears = other.ageInDogYears;
        this.name = other.name;
        this.color = other.color;
    }

    private void playFetch(){
        System.out.println(this.name + "Plays fetch");
    }

    @Override
    public String toString(){
        return this.name + ", " + this.ageInDogYears + ", " + this.color;
    }
}

public class ReflectionTest {
    public static void main(String[] args) throws Exception {
        Class<?> clazz = Class.forName("Dog");
        Constructor<?> constructor = clazz.getDeclaredConstructor(
            String.class,
            Color.class
        ); 

        Object instance = constructor.newInstance("Clifford", Color.RED);

        Field f = clazz.getDeclaredField("color"); // pass argument types if needed
        f.setAccessible(true); 
        Color c = (Color) f.get(instance);
        System.out.println(c);

    }
}