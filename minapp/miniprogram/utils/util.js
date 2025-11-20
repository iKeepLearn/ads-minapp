const baseUrl = 'https://yourdomain.com' // 替换为你的接口地址

function formatTime(date, str = "-", hasTime = false) {
    date = new Date(date)
    const year = date.getFullYear()
    const month = date.getMonth() + 1
    const day = date.getDate()
    const hour = date.getHours()
    const minute = date.getMinutes()
    const second = date.getSeconds()

    if (hasTime) {
        return `${[year, month, day].map(formatNumber).join(str)}  ${[hour, minute, second].map(formatNumber).join(':')}`
    }

    return [year, month, day].map(formatNumber).join(str)
}



const formatNumber = n => {
    n = n.toString()
    return n[1] ? n : `0${n}`
}

// 网络请求
async function request(url, data = {}, method = "GET", needToken = true, options = null) {
    const defaultOption = {
        showLoading: false,
        loadText: '加载中...'
    }

    options = options ? {
        ...defaultOption,
        ...options
    } : defaultOption

    if (options.showLoading) {
        wx.showLoading({
            title: options.loadText,
        })
    }

    let header = {
        'Content-Type': 'application/json;charset=UTF-8'
    }
    wx.showNavigationBarLoading();
    if (needToken) {
        const token = await getToken()
        header["Authorization"] = `Bearer ${token}`
    }

    const curl = `${baseUrl}/${url}?ts=${Date.now()}`

    return new Promise(function (resolve, reject) {
        wx.request({
            url: curl,
            method: method,
            header,
            data: data,
            // timeout: 2000,
            success(res) {
                console.log('api', res)
                wx.hideNavigationBarLoading();
                if (res.statusCode ==401){
                  setLocalStorage('tokenExpireTime', 0)
                  setLocalStorage('token', '')
                  reject()
                }
                if (res.statusCode >= 200 && res.statusCode < 400) {
                    console.info(`接口【${baseUrl}/${url}】请求成功，请求参数为：`, data, `服务端返回：`, res.data);
                    resolve(res.data)
                } else {
                    console.info(`接口【${baseUrl}/${url}】请求失败，请求参数为：`, data, `服务端返回：`, res);
                    let errorMessage = res?.data?.message || res?.message || '请稍候再试'
                    if (isArray(errorMessage)) {
                        errorMessage = errorMessage.join(' ')
                    }
                    if (!isString(errorMessage)) {
                        errorMessage = errorMessage.toString()
                    }
                    wx.showToast({
                        title: errorMessage,
                        icon: "none"
                    })
                    setTimeout(() => {
                        reject(res);
                    }, 1200)
                }
            },
            fail(err) {
                console.log(`接口【${baseUrl}/${url}】请求失败，请求参数为：`, data, "失败原因", err)
                // wx.showToast({
                //   title: err.message || '请稍候再试',
                //   icon: "none"
                // })
                reject(err)
            },
            complete() {
                setTimeout(() => {
                    wx.hideLoading()
                }, 3000)

            }
        })
    })
};

function getWxLoginCode() {
    return new Promise((resolve, reject) => {
        wx.login({
            timeout: 2000,
            success: (res) => {
                if (res.code) {
                    resolve(res.code)
                }
            }
        })
    })

}


async function login() {
    let loginResult
    const deviceInfo = JSON.stringify(wx.getSystemInfoSync())

    try {
        await retryInvocation(async () => {
            const code = await getWxLoginCode()
            try {
                const result = await request("auth/signin", {
                    code,
                    deviceInfo
                }, "POST", false)
                const {
                    expire_time,
                    access_token,
                    openid
                } = result
                const now = Date.now()
                setLocalStorage('tokenExpireTime', now + expire_time)
                setLocalStorage('token', access_token)
                setLocalStorage('openid', openid)
                loginResult = result
                return result
            } catch (err) {
                throw err
            }
        }, 3)

    } catch (err) {
        console.error('login error', err)
        return {}
    }
    return loginResult

}

function setLocalStorage(key, data) {
    wx.setStorageSync(key, data)
}

function getLocalStorage(key) {
    const value = wx.getStorageSync(key) || ''
    return value
}

async function getToken() {
    const now = Date.now()
    let token = getLocalStorage("token")
    const tokenExpireTime = getLocalStorage("tokenExpireTime")

    if (token && tokenExpireTime > now) {
        return token
    } else {
        const {
            access_token
        } = await login()
        return access_token
    }
}




async function requestWithRetry(url, data = {}, method = "GET", needToken = true, options = null) {
    const defaultOption = {
        needToken: false,
        retry: 2,
        delay: 1000,
        showLoading: false,
        loadText: '加载中...'
    }


    options = options ? {
        ...defaultOption,
        ...options
    } : defaultOption

    const result = await retryInvocation(async () => {
        return await request(url, data, method, needToken, options)
    }, options.retry, options.delay)
    return result
}

async function retryInvocation(fn, retries, delay = 1000) {
    console.log({
        retries
    })
    try {
        return await fn()
    } catch (err) {
        console.log('retry failure')
        if (retries === 1) {
            throw err
        }
        // await _delay(delay)
        return await retryInvocation(fn, retries - 1, delay)
    }
}

function copyToClipboard(text, title = "已复制") {
    wx.setClipboardData({
        data: text,
        success(res) {
            wx.getClipboardData({
                success(res) {
                    wx.showToast({
                        title,
                        icon: 'none',
                        duration: 2000
                    })
                }
            })
        }
    })
}

async function uploadFile(filePath) {
    const token = await getToken()
    const header = {
        "Authorization": `Bearer ${token}`,
        'Content-Type': 'multipart/form-data'
    }
    return new Promise((resolve, reject) => {
        wx.uploadFile({
            url: `${baseUrl}/file/upload`,
            filePath,
            header,
            name: "file",
            success(res) {
                let result = res.data
                try {
                    result = JSON.parse(result)
                } catch (err) {
                    console.log('upload file result', result)
                }
                resolve(result)
            },
            fail(err) {
                reject(err)
            }
        })
    })

}

async function downloadFile(url) {
    wx.showLoading({
        title: '处理中...',
        mask: true
    })
    return new Promise((resolve, reject) => {
        wx.downloadFile({
            url,
            success: (res) => {
                if (res.statusCode === 200) {
                    const filePath = res.tempFilePath
                    resolve(filePath)
                }
            },
            fail: (error) => {
                reject(error)
            },
            complete: () => {
                wx.hideLoading()
            }
        })
    })
}

function saveToAlbum(filePath) {
    wx.saveImageToPhotosAlbum({
        filePath,
        success: res => {
            wx.showToast({
                title: '保存成功',
            })
        }
    });
}

async function isAdmin() {
    const result = await requestWithRetry('user/is_admin', {}, "GET", true)
    console.log('isadmin', result)
    wx.stopPullDownRefresh()
    return result.isAdmin
}



function removePunctuation(string) {
    const regex = /[!"#$%&'()*+,-./:;<=>?@[\]^_`{|}~]/g;
    return string.replace(regex, '');
}

function viewImage(image, urls) {
    wx.previewImage({
        urls,
        current: image
    })
}

function isString(value) {
    return Object.prototype.toString.call(value) === '[object String]';
}

function isArray(value) {
    return Object.prototype.toString.call(value) === '[object Array]';
}

function isNumber(value) {
    return Object.prototype.toString.call(value) === '[object Number]';
}

function isFunction(value) {
    return Object.prototype.toString.call(value) === '[object Function]';
}


function checkData(rules, obj) {
    for (let key in rules) {
        if (rules[key].required && !!!obj[key]) {
            wx.showToast({
                title: rules[key].message || '请检查相关数据',
                icon: "none"
            })
            return false
        }

        if (rules[key].func && isFunction(rules[key].func) && !!!rules[key].func(obj[key])) {
            wx.showToast({
                title: rules[key].message || '请检查相关数据',
                icon: "none"
            })
            return false
        }
    }
    return true
}



module.exports = {
    formatTime,
    request,
    setLocalStorage,
    getLocalStorage,
    login,
    retryInvocation,
    requestWithRetry,
    copyToClipboard,
    baseUrl,
    uploadFile,
    downloadFile,
    saveToAlbum,
    isAdmin,
    removePunctuation,
    viewImage,
    isString,
    isArray,
    isNumber,
    getToken,
    checkData,
    isFunction,
}