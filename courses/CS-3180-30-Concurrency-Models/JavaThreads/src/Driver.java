public class Driver {
    public static void main(String[] args) throws InterruptedException {

        Runnable task = () -> {
            for (int i = 1; i <= 5; i++) {
                System.out.println("Worker thread: " + i);
                try {
                    Thread.sleep(500); 
                } catch (InterruptedException e) {}
            }
        };

        Thread worker = new Thread(task);

        worker.start();

        System.out.println("Main launched the thread");

        worker.join();
        System.out.println("Finished main");

    }
}
