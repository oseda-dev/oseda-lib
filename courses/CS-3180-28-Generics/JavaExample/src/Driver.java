import java.util.AbstractList;
import java.util.ArrayList;

class Dog extends Object {
    public void bark(){
        System.out.println("woof");
    }
}

// // dramatic oversimplication, this won't compile
// class ArrayList<E> extends AbstractList<E> {
//     private E[] internalArr;
//     public MyList(){
//         // initialize internalArr
//     }
// }

public class Driver {

    public static <T> T firstOrDefault(ArrayList<T> items, T fallback) {
        if (items.isEmpty()) {
            return fallback;
        }

        T first = items.get(0);
        return first;
    }
    
    public static void main(String[] args) {
        ArrayList<String> names = new ArrayList<>();
        names.add("Ada");

        String result = firstOrDefault(names, "Default");
        System.out.println(result.toUpperCase());

    }


    // public static <T> void printFirstAndObj(ArrayList<T> list, Object o){
    //     T first = list.get(0);

    //     System.out.println("First of list was: " + first);
    //     System.out.println("Object was: " + o);

    //     if(o instanceof T){
    //         System.out.println("T was the same type as o");
    //     }

    // }
}
