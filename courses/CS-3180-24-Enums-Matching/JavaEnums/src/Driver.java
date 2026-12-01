enum Connection {
    DISCONNECTED,
    CONNECTING,
    CONNECTED;

    public boolean isReady() {
        return this == CONNECTED;
    }

    @Override
    public String toString(){
        return "ConnectionType: " + name();
    }
}

public class Driver {
    public static void main(String[] args) {
        Connection c = Connection.DISCONNECTED;
        c = Connection.CONNECTING;

        if(!c.isReady()){
            c = Connection.CONNECTED;
        }

        System.out.println(c);
    }
}