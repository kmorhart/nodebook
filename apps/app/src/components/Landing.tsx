import styles from './Landing.module.css'
import { useEffect, useState } from 'react';
import { useSuspenseQuery } from '@tanstack/react-query';
import { meQueryOptions } from '../query/authQueries';

export default function Landing() {
    const { data } = useSuspenseQuery(meQueryOptions);

    return (
        <div className={styles.landing}>
            <div className={styles.welcome}>
                <h1>Welcome to nodebook, {data?.username}</h1>
                <br></br>
                <Clock />
            </div>
        </div>
    )
}

function Clock() {
    const [time, setTime] = useState(() => new Date());

    useEffect(() => {
        // Update the time every second
        const timerId = setInterval(() => {
        setTime(new Date());
        }, 500);

        // Cleanup function: stops the timer when the component unmounts
        return () => clearInterval(timerId);
    }, []);

    return (
        <h3 className={styles.clock}>
            {time.toLocaleTimeString([], {
                hour: '2-digit',
                minute: '2-digit',
                second: '2-digit',
            })}
        </h3>
    );
}